import { limits } from "../../shares/plans";
import { Legal, Mail } from ".";

export function Privacy() {
  return (
    <Legal
      title="Privacy Policy"
      intro="Kadar is made by Kaleidal. It records on your computer and keeps your clips there. We only see what you choose to share, and we never sell it or use it for ads."
    >
      <h2>On your computer</h2>
      <p>
        Recording, saving, editing and your clip library all happen on your device, and you don't need an account for any of it.
        Your screen, audio and microphone never reach us unless you share or back up a clip.
      </p>
      <p>
        If you import from Medal, Kadar reads Medal's library on your computer and downloads your clips straight from medal.tv. That
        goes nowhere near our servers.
      </p>

      <h2>Your account</h2>
      <p>You only need an account to share clips. When you make one, we keep:</p>
      <ul>
        <li>Your name, email address and profile picture.</li>
        <li>A hashed password if you sign up with email. We never see or store the password itself.</li>
        <li>
          Your Discord user ID and the sign-in tokens Discord gives us if you sign in with Discord. We ask Discord only for your
          profile and email, and use them only to sign you in.
        </li>
        <li>For each signed-in device: its IP address, what kind of device and app it is, and when the session ends.</li>
        <li>Your plan, so we know which limits apply to you.</li>
      </ul>

      <h2>Clips you share</h2>
      <p>
        When you share or back up a clip, we store the video, a thumbnail, and its title, game, length, size, resolution and when it
        was recorded.
      </p>
      <p>
        <strong>Anyone with a clip's link can watch and download it</strong>, and the page shows your account name next to it.
        Links aren't listed or searchable on our site, but whoever you send one to can pass it on, and apps like Discord show a
        preview when a link is posted.
      </p>
      <p>
        Links on Free last up to {limits.free.days} days. After that the clip and its files are deleted. On Plus, links last as long
        as you choose. Deleting a share in Kadar removes its files right away.
      </p>

      <h2>Payments</h2>
      <p>
        Plus is sold through <a href="https://polar.sh">Polar</a>, which handles checkout, taxes and your payment details. We never
        see your card. Polar tells us whether your subscription is active.
      </p>

      <h2>Who else handles your data</h2>
      <ul>
        <li>
          <strong>Cloudflare</strong> runs our site, database and clip storage.
        </li>
        <li>
          <strong>Discord</strong>, if you sign in with it.
        </li>
        <li>
          <strong>Polar</strong>, if you buy Plus.
        </li>
      </ul>
      <p>
        Each only gets what it needs to do that job. Like most servers, ours keep short-lived logs of requests, including IP addresses,
        to keep the service running and fix problems.
      </p>

      <h2>What we don't do</h2>
      <ul>
        <li>No ads, analytics, or tracking in the app or on this site.</li>
        <li>No selling or renting your data to anyone.</li>
        <li>No training AI on your clips.</li>
        <li>No cookies beyond the one that keeps you signed in.</li>
      </ul>

      <h2>Your choices</h2>
      <p>
        You can rename or delete any share in Kadar at any time. Deleting your account from its account settings removes it and every
        clip you shared right away, and cancels Plus if you have it. To get a copy of your data or correct it, email <Mail />, and
        we'll do it within 30 days. Depending on where you live, you may have more rights over your data. Ask us and we'll honor
        them.
      </p>

      <h2>Children</h2>
      <p>Kadar isn't meant for anyone under 13, and we don't knowingly keep data about them. If you think we do, let us know and we'll delete it.</p>

      <h2>Changes</h2>
      <p>If we change this policy, we'll update the date above. For bigger changes, we'll tell you in Kadar or by email first.</p>

      <h2>Contact</h2>
      <p>
        Questions about your privacy go to <Mail />.
      </p>
    </Legal>
  );
}
