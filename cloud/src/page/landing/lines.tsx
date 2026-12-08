const LINES = [
  ["Every voice on its own track.", "Turn a friend down without losing the game."],
  ["Cut it on a filmstrip.", "Skip the waiting, keep the play, export an MP4."],
  ["One link, and it plays in Discord.", "Paste it in chat and it plays right there."],
  ["Finds your games by itself.", "Steam, Epic, GOG, Lutris, Heroic and the rest."],
  ["Bring your Medal clips.", "Titles and all."],
  ["No ads.", "It's your footage."],
];

export function Lines() {
  return (
    <section class="lines">
      {LINES.map(([lead, rest]) => (
        <p>
          <b>{lead}</b> {rest}
        </p>
      ))}
    </section>
  );
}
