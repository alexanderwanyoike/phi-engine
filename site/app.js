// Interactive screenshot switcher, tutorial tabs, and clipboard buttons.

const SHOWCASE_DATA = {
  citadel: {
    src: "assets/neon_citadel_3d.png",
    alt: "Neon Citadel 3D PBR and HDR Bloom rendered by Phi Engine on Vulkan",
    caption: "examples/neon_citadel_3d — 3D Forward+ PBR + Point Lights + 5-Level HDR Mip-Chain Bloom",
  },
  survivors: {
    src: "assets/neon_survivors.png",
    alt: "Neon Survivors 2D TypeScript arcade game with HDR Bloom rendered by Phi Engine",
    caption: "examples/neon_survivors — Multi-File TypeScript in QuickJS + SDF Neon Sprites + HUD + Procedural SFX",
  },
};

document.querySelectorAll(".pill-tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    const key = btn.dataset.showcase;
    const item = SHOWCASE_DATA[key];
    if (!item) return;

    document.querySelectorAll(".pill-tab").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");

    const img = document.getElementById("showcase-img");
    const caption = document.getElementById("showcase-caption");
    if (img) {
      img.src = item.src;
      img.alt = item.alt;
    }
    if (caption) {
      caption.textContent = item.caption;
    }
  });
});

document.querySelectorAll(".guide-tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    const target = tab.dataset.panel;
    document.querySelectorAll(".guide-tab").forEach((t) => t.classList.remove("active"));
    document.querySelectorAll(".guide-panel").forEach((p) => p.classList.remove("active"));
    tab.classList.add("active");
    const panel = document.getElementById(target);
    if (panel) panel.classList.add("active");
  });
});

document.querySelectorAll(".copy-btn").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const pre = btn.parentElement?.querySelector("pre");
    if (!pre) return;
    try {
      await navigator.clipboard.writeText(pre.innerText);
      const prev = btn.textContent;
      btn.textContent = "Copied!";
      setTimeout(() => {
        btn.textContent = prev;
      }, 1400);
    } catch {
      btn.textContent = "Copy failed";
    }
  });
});
