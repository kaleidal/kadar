import { limits } from "../../shares/plans";
import { Legal, Mail } from ".";

export function Terms() {
  return (
    <Legal
      title="Terms of Service"
      intro="These terms cover the Kadar app and kadar.kaleid.al, both made by Kaleidal. By using Kadar, you agree to them."
    >
      <h2>Using Kadar</h2>
      <p>
        You can use the app for free, with or without an account. It's free software under the GNU General Public License, version 3
        or later, so you can also study, change and share it under that license. Please don't use it to get around the limits of
        Kadar's cloud.
      </p>
      <p>
        You need to be at least 13 to use Kadar, and old enough where you live to agree to these terms, or have a parent or guardian
        agree for you.
      </p>

      <h2>Your account</h2>
      <p>
        Keep your sign-in details safe, and keep your account details accurate. You're responsible for what happens under your
        account. If you think someone else has gotten into it, tell us.
      </p>

      <h2>Your clips</h2>
      <p>
        Your clips are yours. When you share or back one up, you let us store it, copy it, and show it to anyone with its link, but
        only to run Kadar for you. That permission ends when you delete the clip.
      </p>
      <p>
        Only share clips you have the right to share. Recording your own gameplay is fine, but some games and events have rules of
        their own, and it's on you to follow them.
      </p>

      <h2>What's not allowed</h2>
      <p>Don't use Kadar to share or do anything that:</p>
      <ul>
        <li>is illegal, or sexualizes minors in any way;</li>
        <li>shows someone's intimate images, or their private information, without their consent;</li>
        <li>harasses, threatens, or incites violence or hatred against anyone;</li>
        <li>infringes someone else's copyright or other rights;</li>
        <li>contains malware, or is meant to deceive or defraud people;</li>
        <li>uses our storage as general file hosting, or gets around plan limits;</li>
        <li>attacks, overloads, or scrapes our service.</li>
      </ul>
      <p>
        We may remove clips or close accounts that break these rules, usually with notice, and right away when the harm is serious.
        To report a clip, or to send a copyright notice, email <Mail /> with its link and what's wrong.
      </p>

      <h2>Plans and billing</h2>
      <p>
        Free comes with the limits shown on our site, and its links expire after {limits.free.days} days at most. Plus costs what our
        site says when you subscribe. It's sold through Polar and renews automatically until you cancel.
      </p>
      <p>
        You can cancel any time, and Plus stays active until the end of the period you paid for. Clips you shared on Plus stay up after
        that, but new shares follow Free's limits. If you were charged by mistake, email us and we'll put it right.
      </p>
      <p>We may change plans, limits or prices. If a change affects what you pay, we'll tell you before it applies.</p>

      <h2>Keep your own copies</h2>
      <p>
        We work hard to keep shared clips safe and online, but we can't promise the service will never go down or lose something. The
        copy on your computer is the original. Don't let a link be the only copy of a clip that matters to you.
      </p>

      <h2>Disclaimers</h2>
      <p>
        Kadar is provided as is, without warranties of any kind, as far as the law allows. To that same extent, Kaleidal isn't liable
        for indirect, incidental or consequential damages, or for lost data or profits. Our total liability for any claim is capped at
        what you paid us in the 12 months before it, or $20, whichever is more.
      </p>

      <h2>Ending things</h2>
      <p>
        You can stop using Kadar and delete your account in its settings at any time. We may suspend or end your access if you break these
        terms. If we ever shut Kadar's online service down, we'll give you at least 30 days' notice to save your clips.
      </p>

      <h2>Changes</h2>
      <p>
        We may update these terms. When we do, we'll change the date above, and for meaningful changes we'll tell you in Kadar or by
        email. If you keep using Kadar after that, you accept the new terms.
      </p>

      <h2>Contact</h2>
      <p>
        Questions about these terms go to <Mail />.
      </p>
    </Legal>
  );
}
