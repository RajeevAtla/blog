(() => {
  const key = "blog-theme";
  const root = document.documentElement;
  const isTheme = (value) => value === "light" || value === "dark";
  let choice = "system";

  try {
    const saved = localStorage.getItem(key);
    if (isTheme(saved)) choice = saved;
  } catch {
    // CSS still follows the system preference when storage is unavailable.
  }

  function apply(value) {
    if (isTheme(value)) root.dataset.theme = value;
    else delete root.dataset.theme;
  }

  apply(choice);

  document.addEventListener("DOMContentLoaded", () => {
    const control = document.querySelector("#theme");
    control.value = choice;
    control.parentElement.hidden = false;
    control.addEventListener("change", () => {
      const value = control.value;
      apply(value);
      try {
        if (isTheme(value)) localStorage.setItem(key, value);
        else localStorage.removeItem(key);
      } catch {
        // The preference still applies to the current page.
      }
    });
  });
})();
