use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use ashpd::zbus;
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry::WlRegistry,
};

const PROTOCOLS: [&str; 4] = [
    "ext_foreign_toplevel_list_v1",
    "ext_foreign_toplevel_image_capture_source_manager_v1",
    "ext_image_copy_capture_manager_v1",
    "zwp_linux_dmabuf_v1",
];
const KESTREL: &str = "com.lantharos.Kestrel";
const PATH: &str = "/com/lantharos/Kestrel/WindowCapture";
const INTERFACE: &str = "com.lantharos.Kestrel.WindowCapture";

static ASKED: AtomicBool = AtomicBool::new(false);

pub async fn connect() -> Result<Option<Connection>> {
    let Ok(connection) = Connection::connect_to_env() else {
        return Ok(None);
    };
    if advertised(&connection)? {
        return Ok(Some(connection));
    }
    if ASKED.swap(true, Ordering::Relaxed) || request_access().await.is_err() {
        return Ok(None);
    }
    Ok(advertised(&connection)?.then_some(connection))
}

fn advertised(connection: &Connection) -> Result<bool> {
    let (globals, _) = registry_queue_init::<Registry>(connection)?;
    Ok(globals.contents().with_list(|globals| {
        PROTOCOLS
            .iter()
            .all(|protocol| globals.iter().any(|global| global.interface == *protocol))
    }))
}

async fn request_access() -> zbus::Result<()> {
    zbus::Connection::session()
        .await?
        .call_method(Some(KESTREL), PATH, Some(INTERFACE), "RequestAccess", &())
        .await?;
    Ok(())
}

struct Registry;

impl Dispatch<WlRegistry, GlobalListContents> for Registry {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
