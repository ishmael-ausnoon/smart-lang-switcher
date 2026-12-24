const nav = document.querySelector(".nav-wrap");

window.addEventListener(
  "scroll",
  () => nav.classList.toggle("scrolled", window.scrollY > 12),
  { passive: true }
);

const revealObserver = new IntersectionObserver(
  (entries) => {
    entries.forEach((entry) => {
      if (entry.isIntersecting) {
        entry.target.classList.add("visible");
        revealObserver.unobserve(entry.target);
      }
    });
  },
  { threshold: 0.12 }
);

document.querySelectorAll(".reveal").forEach((element) => {
  revealObserver.observe(element);
});

const demoStage = document.querySelector(".demo-stage");

if (demoStage && window.matchMedia("(pointer: fine)").matches) {
  demoStage.addEventListener("mousemove", (event) => {
    const rect = demoStage.getBoundingClientRect();
    const x = (event.clientX - rect.left) / rect.width - 0.5;
    const y = (event.clientY - rect.top) / rect.height - 0.5;
    const windowCard = demoStage.querySelector(".app-window");
    windowCard.style.transform =
      `rotateY(${-4 + x * 4}deg) rotateX(${2 - y * 4}deg)`;
  });

  demoStage.addEventListener("mouseleave", () => {
    demoStage.querySelector(".app-window").style.transform =
      "rotateY(-4deg) rotateX(2deg)";
  });
}
