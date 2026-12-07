(() => {
  const key = "blog-theme";
  const root = document.documentElement;
  const isTheme = (value) => value === "light" || value === "dark";
  let choice;

  try {
    const saved = localStorage.getItem(key);
    if (isTheme(saved)) choice = saved;
  } catch {
    // CSS still follows the system preference when storage is unavailable.
  }

  if (choice) root.dataset.theme = choice;

  document.addEventListener("DOMContentLoaded", () => {
    const control = document.querySelector("#theme");
    const system = matchMedia("(prefers-color-scheme: dark)");
    const dark = () => (choice ? choice === "dark" : system.matches);
    const update = () => {
      control.setAttribute("aria-pressed", String(dark()));
      control.title = dark() ? "Switch to light mode" : "Switch to dark mode";
    };

    update();
    control.hidden = false;
    system.addEventListener("change", update);
    control.addEventListener("click", () => {
      choice = dark() ? "light" : "dark";
      root.dataset.theme = choice;
      update();
      try {
        localStorage.setItem(key, choice);
      } catch {
        // The preference still applies to the current page.
      }
    });
  });
})();
