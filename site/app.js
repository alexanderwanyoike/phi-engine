document.querySelectorAll(".code-tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    const group = tab.closest("[data-tab-group]");
    if (!group) return;
    const target = tab.dataset.target;
    group.querySelectorAll(".code-tab").forEach((btn) => btn.classList.remove("active"));
    group.querySelectorAll(".code-panel").forEach((panel) => panel.classList.remove("active"));
    tab.classList.add("active");
    const active = group.querySelector(`#${target}`);
    if (active) active.classList.add("active");
  });
});

document.querySelectorAll(".copy-btn").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const pre = btn.parentElement?.querySelector("pre");
    if (!pre) return;
    try {
      await navigator.clipboard.writeText(pre.innerText);
      const original = btn.textContent;
      btn.textContent = "Copied";
      setTimeout(() => {
        btn.textContent = original;
      }, 1400);
    } catch {
      btn.textContent = "Failed";
    }
  });
});
