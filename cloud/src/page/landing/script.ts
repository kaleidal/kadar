import { html } from "hono/html";

export const script = html`<script>
  (() => {
    const buffer = document.querySelector("[data-buffer]");
    const key = document.querySelector("[data-save]");
    let hide;
    const save = () => {
      key.classList.remove("down");
      buffer.classList.remove("saving");
      void buffer.offsetWidth;
      key.classList.add("down");
      buffer.classList.add("saving");
      clearTimeout(hide);
      hide = setTimeout(() => buffer.classList.remove("saving"), 2600);
    };
    key.addEventListener("click", save);
    document.addEventListener("keydown", (event) => {
      if (event.key !== "F8" || event.repeat) return;
      event.preventDefault();
      save();
    });
    key.addEventListener("animationend", () => key.classList.remove("down"));
  })();
</script>`;
