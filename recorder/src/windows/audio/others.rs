//! The Desktop track when the game and Discord have tracks of their own.
//!
//! Windows can capture one app's sound, or everything but one app's, never
//! everything but several. So this finds each app that has sound open, captures
//! the ones that are none of Kadar, the game and Discord, and mixes them on a
//! shared timeline, the way they'd have reached the speakers together.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::Result;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    Media::Audio::*,
    System::{
        Com::{CLSCTX_ALL, CoCreateInstance},
        Threading::WaitForMultipleObjects,
    },
};
use windows::core::Interface;

use super::super::clock::Clock;
use super::{CHANNELS_STEREO, activate, open, processes};
use crate::{
    encode::opus::{Encoder, SAMPLE_RATE, samples_duration},
    output::Output,
};

/// How long sound waits for slower apps before it's mixed and encoded.
const LATENCY: Duration = Duration::from_millis(120);
/// How often Kadar looks for apps that started or stopped playing.
const SCAN: Duration = Duration::from_secs(1);
/// Packets this close to where an app's last one ended continue it.
const JITTER: u64 = SAMPLE_RATE as u64 / 50;
/// WaitForMultipleObjects takes at most 64 handles, one of them the quit event.
const MOST_APPS: usize = 63;

struct App {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    ready: HANDLE,
    next: Option<u64>,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}

pub struct Others {
    excluded: Vec<u32>,
    apps: HashMap<u32, App>,
    scanned: Option<Instant>,
    /// Interleaved stereo samples, the first at frame \`start\`.
    timeline: VecDeque<f32>,
    start: u64,
    encoder: Encoder,
    track: usize,
    output: Arc<Mutex<Output>>,
    clock: Clock,
}

impl Others {
    pub fn open(
        excluded: Vec<u32>,
        encoder: Encoder,
        track: usize,
        output: &Arc<Mutex<Output>>,
        clock: Clock,
    ) -> Self {
        let start = frame(clock.elapsed().saturating_sub(LATENCY));
        Self {
            excluded,
            apps: HashMap::new(),
            scanned: None,
            timeline: VecDeque::new(),
            start,
            encoder,
            track,
            output: output.clone(),
            clock,
        }
    }

    pub fn run(&mut self, quit: HANDLE) -> Result<()> {
        loop {
            if self.scanned.is_none_or(|scanned| scanned.elapsed() >= SCAN) {
                self.scan();
                self.scanned = Some(Instant::now());
            }
            let mut handles = vec![quit];
            let pids: Vec<u32> = self.apps.keys().copied().collect();
            handles.extend(pids.iter().map(|pid| self.apps[pid].ready));
            let woken = unsafe { WaitForMultipleObjects(&handles, false, 10) };
            if woken == WAIT_OBJECT_0 {
                return Ok(());
            }
            for pid in pids {
                if let Err(error) = self.read(pid) {
                    eprintln!("Stopped recording the sound of process {pid}: {error:#}");
                    self.apps.remove(&pid);
                }
            }
            self.mix()?;
        }
    }

    /// Opens captures for apps that started playing and drops the ones that
    /// went away.
    fn scan(&mut self) {
        let processes = processes::running();
        let wanted = wanted(&processes, &sessions(), &self.excluded);
        self.apps.retain(|pid, _| wanted.contains(pid));
        for pid in wanted {
            if self.apps.len() >= MOST_APPS {
                break;
            }
            if self.apps.contains_key(&pid) {
                continue;
            }
            match capture(pid) {
                Ok(app) => {
                    self.apps.insert(pid, app);
                }
                Err(error) => eprintln!("Couldn't record the sound of process {pid}: {error:#}"),
            }
        }
    }

    fn read(&mut self, pid: u32) -> Result<()> {
        let app = self.apps.get_mut(&pid).expect("reading an app Kadar has");
        while unsafe { app.capture.GetNextPacketSize() }? > 0 {
            let (mut data, mut frames, mut flags, mut position) = (std::ptr::null_mut(), 0, 0, 0);
            unsafe {
                app.capture.GetBuffer(
                    &mut data,
                    &mut frames,
                    &mut flags,
                    None,
                    Some(&mut position),
                )
            }?;
            if frames == 0 {
                unsafe { app.capture.ReleaseBuffer(0) }?;
                break;
            }
            let count = frames as usize;
            let captured = if position == 0 {
                self.clock.elapsed().saturating_sub(samples_duration(count))
            } else {
                self.clock.since(position as i64)
            };
            let mut at = frame(captured);
            if let Some(next) = app.next
                && next.abs_diff(at) < JITTER
            {
                at = next;
            }
            app.next = Some(at + count as u64);
            if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 {
                let samples = unsafe { super::samples(data, count * usize::from(CHANNELS_STEREO)) };
                add(&mut self.timeline, self.start, at, samples);
            }
            unsafe { app.capture.ReleaseBuffer(frames) }?;
        }
        Ok(())
    }

    /// Encodes everything old enough that no app should still add to it.
    fn mix(&mut self) -> Result<()> {
        let until = frame(self.clock.elapsed().saturating_sub(LATENCY));
        if until <= self.start {
            return Ok(());
        }
        let length = ((until - self.start) as usize) * usize::from(CHANNELS_STEREO);
        if self.timeline.len() < length {
            self.timeline.resize(length, 0.0);
        }
        let samples: Vec<f32> = self
            .timeline
            .drain(..length)
            .map(|sample| sample.clamp(-1.0, 1.0))
            .collect();
        let captured = duration(self.start);
        self.start = until;
        let (output, track) = (&self.output, self.track);
        self.encoder.push(&samples, captured, |packet| {
            output
                .lock()
                .expect("the output is poisoned")
                .push_audio(track, packet);
        })
    }
}

/// Adds an app's samples into the timeline at their frame. Sound older than
/// what's already been encoded is dropped.
fn add(timeline: &mut VecDeque<f32>, start: u64, at: u64, samples: &[f32]) {
    let channels = usize::from(CHANNELS_STEREO);
    let skip = start.saturating_sub(at) as usize * channels;
    let Some(samples) = samples.get(skip..) else {
        return;
    };
    let offset = at.saturating_sub(start) as usize * channels;
    if timeline.len() < offset + samples.len() {
        timeline.resize(offset + samples.len(), 0.0);
    }
    for (slot, sample) in timeline.range_mut(offset..).zip(samples) {
        *slot += sample;
    }
}

/// The apps to capture: those with sound open that aren't excluded, without
/// one whose parent is already captured (a capture includes its children), and
/// without any that started an excluded app, since capturing those would
/// record the excluded app too.
fn wanted(
    processes: &HashMap<u32, (String, u32)>,
    playing: &HashSet<u32>,
    excluded: &[u32],
) -> HashSet<u32> {
    let ancestors = |pid: u32| {
        let mut chain = Vec::new();
        let mut current = pid;
        while let Some((_, parent)) = processes.get(&current) {
            if *parent == 0 || chain.contains(parent) || chain.len() > 64 {
                break;
            }
            chain.push(*parent);
            current = *parent;
        }
        chain
    };
    let excluded_lines: Vec<(u32, Vec<u32>)> =
        excluded.iter().map(|&pid| (pid, ancestors(pid))).collect();
    let capturable: HashSet<u32> = playing
        .iter()
        .copied()
        .filter(|&pid| {
            pid != 0
                && excluded_lines
                    .iter()
                    .all(|(excluded, line)| pid != *excluded && !line.contains(&pid))
                && !ancestors(pid)
                    .iter()
                    .any(|parent| excluded.contains(parent))
        })
        .collect();
    capturable
        .iter()
        .copied()
        .filter(|&pid| {
            !ancestors(pid)
                .iter()
                .any(|parent| capturable.contains(parent))
        })
        .collect()
}

/// The processes with sound open on any speaker or headset.
fn sessions() -> HashSet<u32> {
    let mut pids = HashSet::new();
    let _ = (|| -> Result<()> {
        let devices: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
        let endpoints = unsafe { devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }?;
        for index in 0..unsafe { endpoints.GetCount() }? {
            let Ok(device) = (unsafe { endpoints.Item(index) }) else {
                continue;
            };
            let Ok(manager) =
                (unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) })
            else {
                continue;
            };
            let Ok(list) = (unsafe { manager.GetSessionEnumerator() }) else {
                continue;
            };
            for session in 0..unsafe { list.GetCount() }.unwrap_or(0) {
                let Some(control) = (unsafe { list.GetSession(session) })
                    .ok()
                    .and_then(|control| control.cast::<IAudioSessionControl2>().ok())
                else {
                    continue;
                };
                if unsafe { control.GetState() }
                    .is_ok_and(|state| state == AudioSessionStateExpired)
                {
                    continue;
                }
                if let Ok(pid) = unsafe { control.GetProcessId() } {
                    pids.insert(pid);
                }
            }
        }
        Ok(())
    })();
    pids
}

fn capture(pid: u32) -> Result<App> {
    let client = activate::only(pid)?;
    let (capture, ready) = open(&client, CHANNELS_STEREO, true)?;
    Ok(App {
        client,
        capture,
        ready,
        next: None,
    })
}

fn frame(time: Duration) -> u64 {
    (time.as_nanos() * u128::from(SAMPLE_RATE) / 1_000_000_000) as u64
}

fn duration(frame: u64) -> Duration {
    Duration::from_nanos((u128::from(frame) * 1_000_000_000 / u128::from(SAMPLE_RATE)) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(entries: &[(u32, &str, u32)]) -> HashMap<u32, (String, u32)> {
        entries
            .iter()
            .map(|&(pid, name, parent)| (pid, (name.to_string(), parent)))
            .collect()
    }

    #[test]
    fn leaves_out_excluded_apps_and_whatever_started_them() {
        let processes = tree(&[
            (1, "explorer.exe", 0),
            (10, "epic.exe", 1),
            (11, "game.exe", 10),
            (20, "discord.exe", 1),
            (21, "discord.exe", 20),
            (30, "spotify.exe", 1),
            (31, "spotify.exe", 30),
            (40, "chrome.exe", 1),
        ]);
        let playing = HashSet::from([1, 10, 11, 21, 30, 31, 40]);
        let wanted = wanted(&processes, &playing, &[11, 20]);
        assert_eq!(wanted, HashSet::from([30, 40]));
    }

    #[test]
    fn mixes_overlapping_sound() {
        let mut timeline = VecDeque::new();
        add(&mut timeline, 100, 100, &[0.25, 0.25, 0.25, 0.25]);
        add(&mut timeline, 100, 101, &[0.5, 0.5, 0.5, 0.5]);
        add(&mut timeline, 100, 98, &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!(timeline, [1.25, 1.25, 0.75, 0.75, 0.5, 0.5]);
    }
}

#[cfg(test)]
mod live {
    use super::*;

    /// Run by hand with sound playing: \`cargo test -p kadar-recorder live -- --ignored --nocapture\`.
    #[test]
    #[ignore]
    fn hears_apps_playing() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            )
        };
        let processes = processes::running();
        let playing = sessions();
        let discord = processes::discord();
        let excluded: Vec<u32> = [Some(std::process::id()), discord]
            .into_iter()
            .flatten()
            .collect();
        let wanted = wanted(&processes, &playing, &excluded);
        let name = |pid: &u32| {
            processes
                .get(pid)
                .map_or("?", |(name, _)| name.as_str())
                .to_string()
        };
        println!(
            "playing: {:?}",
            playing
                .iter()
                .map(|pid| (pid, name(pid)))
                .collect::<Vec<_>>()
        );
        println!(
            "discord: {discord:?}, capturing: {:?}",
            wanted
                .iter()
                .map(|pid| (pid, name(pid)))
                .collect::<Vec<_>>()
        );
        let mut apps: Vec<(u32, App)> = wanted
            .iter()
            .filter_map(|&pid| capture(pid).ok().map(|app| (pid, app)))
            .collect();
        let started = Instant::now();
        let mut heard: HashMap<u32, (usize, f32)> = HashMap::new();
        while started.elapsed() < Duration::from_secs(3) {
            std::thread::sleep(Duration::from_millis(10));
            for (pid, app) in &mut apps {
                while unsafe { app.capture.GetNextPacketSize() }.unwrap_or(0) > 0 {
                    let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                    unsafe {
                        app.capture
                            .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                    }
                    .unwrap();
                    let entry = heard.entry(*pid).or_default();
                    entry.0 += frames as usize;
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 {
                        let samples = unsafe { super::super::samples(data, frames as usize * 2) };
                        entry.1 = samples
                            .iter()
                            .fold(entry.1, |peak, sample| peak.max(sample.abs()));
                    }
                    unsafe { app.capture.ReleaseBuffer(frames) }.unwrap();
                }
            }
        }
        for (pid, (frames, peak)) in heard {
            println!("{pid} {}: {frames} frames, peak {peak:.3}", name(&pid));
        }
    }
}
