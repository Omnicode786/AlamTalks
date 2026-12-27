(() => {
  "use strict";
  const $ = (selector) => document.querySelector(selector);
  const $$ = (selector) => [...document.querySelectorAll(selector)];
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  let motionPaused = false;
  let media;
  let lenis;
  const nav = $(".site-nav");
  let compact = false;
  function updateNav() {
    const next = scrollY > 75;
    if (compact !== next) {
      nav.classList.toggle("compact", next);
      compact = next;
    }
    const problem = $(".problem-scene").getBoundingClientRect();
    nav.classList.toggle(
      "on-dark",
      problem.top < 50 && problem.bottom > innerHeight * 0.4,
    );
  }
  addEventListener("scroll", updateNav, { passive: true });
  updateNav();

  function configureMotion() {
    if (media) media.revert();
    if (window.AlamMotion) {
      media = window.AlamMotion.mount({ paused: motionPaused });
      return;
    }
    if (!window.gsap || !window.ScrollTrigger) return;
    gsap.registerPlugin(ScrollTrigger);
    media = gsap.matchMedia();
    media.add("(prefers-reduced-motion: no-preference)", () => {
      if (motionPaused) return;
      const desktop = matchMedia("(min-width: 901px)").matches;
      const cleanups = [];
      if (window.Lenis && matchMedia("(pointer: fine)").matches) {
        lenis = new Lenis({
          autoRaf: false,
          lerp: 0.085,
          smoothWheel: true,
          anchors: true,
        });
        lenis.on("scroll", ScrollTrigger.update);
        const tick = (time) => lenis.raf(time * 1000);
        gsap.ticker.add(tick);
        cleanups.push(() => {
          gsap.ticker.remove(tick);
          lenis.destroy();
          lenis = null;
        });
      }
      gsap.from(".hero-heading", {
        y: 25,
        duration: 1,
        ease: "power3.out",
        clearProps: "transform",
      });
      gsap.from(".mosaic-tile", {
        scale: 0.72,
        rotation: (i) => ((i % 3) - 1) * 35,
        duration: 1.1,
        stagger: { amount: 0.3, from: "center" },
        ease: "power3.out",
        clearProps: "transform",
      });
      gsap.to(".orbit-art", {
        rotation: 35,
        ease: "none",
        scrollTrigger: {
          trigger: ".intro",
          start: "top bottom",
          end: "bottom top",
          scrub: 1,
        },
      });
      gsap.to(".orbit-center", {
        rotation: -35,
        ease: "none",
        scrollTrigger: {
          trigger: ".intro",
          start: "top bottom",
          end: "bottom top",
          scrub: 1,
        },
      });
      const problem = gsap.timeline({
        scrollTrigger: {
          trigger: ".problem-scene",
          start: "top top",
          end: "bottom bottom",
          scrub: 0.7,
        },
      });
      problem.fromTo(
        ".problem-glass",
        { scale: 0.94, borderRadius: 18 },
        { scale: 1, borderRadius: 4, duration: 0.4 },
      );
      problem.to(
        ".problem-pills span",
        {
          y: (i) => (i % 2 ? -1 : 1) * 18,
          rotation: (i) => ((i % 3) - 1) * 5,
          stagger: 0.025,
          duration: 0.4,
        },
        0.1,
      );
      problem.to(
        ".problem-glass",
        { scale: 0.96, y: -20, duration: 0.25 },
        0.75,
      );
      if (desktop) {
        const reveal = gsap.timeline({
          scrollTrigger: {
            trigger: ".demo-scene",
            start: "top 70%",
            end: "center center",
            scrub: 0.9,
          },
        });
        reveal.from(".demo-shell", {
          scale: 0.82,
          y: 100,
          rotationX: 8,
          transformPerspective: 1000,
          duration: 1,
        });
        reveal.from(
          ".demo-backdrop span",
          {
            scale: 0.6,
            rotation: (i) => (i % 2 ? 8 : -8),
            stagger: 0.04,
            duration: 1,
          },
          0,
        );
        gsap.to(".roadmap-cards", {
          rotation: 28,
          ease: "none",
          scrollTrigger: {
            trigger: ".roadmap-section",
            start: "top top",
            end: "bottom bottom",
            scrub: 1,
          },
        });
      }
      $$(".highlight-card").forEach((card) => {
        gsap.from(card, {
          y: 45,
          scale: 0.98,
          ease: "power3.out",
          duration: 0.9,
          immediateRender: false,
          scrollTrigger: { trigger: card, start: "top 88%", once: true },
        });
        gsap.to(card.querySelector(".picture-glass"), {
          rotation: 0,
          y: -10,
          ease: "none",
          scrollTrigger: {
            trigger: card,
            start: "top bottom",
            end: "bottom top",
            scrub: 1,
          },
        });
      });
      $$(".folder-sheet").forEach((folder, i) =>
        gsap.to(folder, {
          y: -(i + 1) * 5,
          ease: "none",
          scrollTrigger: {
            trigger: ".folders-section",
            start: "top bottom",
            end: "bottom top",
            scrub: 0.7,
          },
        }),
      );
      gsap.to(".connection-mark", {
        rotation: 20,
        ease: "none",
        scrollTrigger: {
          trigger: ".connection",
          start: "top bottom",
          end: "bottom top",
          scrub: 1,
        },
      });
      gsap.to(".hand-minute", {
        rotation: 210,
        ease: "none",
        scrollTrigger: {
          trigger: ".community-clock",
          start: "top bottom",
          end: "bottom top",
          scrub: 0.6,
        },
      });
      gsap.to(".outro-pixels i", {
        y: (i) => (i % 2 ? 1 : -1) * 45,
        ease: "none",
        scrollTrigger: {
          trigger: ".outro",
          start: "top bottom",
          end: "bottom bottom",
          scrub: 1,
        },
      });
      const headlines = [
        "your conversations",
        "your calls home",
        "your group chats",
        "your shared moments",
      ];
      let headlineIndex = 0;
      const heroTimer = setInterval(() => {
        if (document.hidden || scrollY > innerHeight) return;
        headlineIndex = (headlineIndex + 1) % headlines.length;
        const el = $("[data-rotating]");
        gsap.to(el, {
          y: -12,
          duration: 0.22,
          ease: "power2.in",
          onComplete: () => {
            el.textContent = headlines[headlineIndex];
            gsap.fromTo(
              el,
              { y: 15 },
              { y: 0, duration: 0.5, ease: "power3.out" },
            );
          },
        });
        const tiles = $$(".mosaic-tile");
        for (let i = 0; i < 6; i++) {
          const tile = tiles[(headlineIndex * 7 + i * 5) % tiles.length];
          gsap.to(tile, {
            rotation: "+=90",
            scale: 0.92,
            duration: 0.7,
            ease: "power3.inOut",
            yoyo: true,
            repeat: 1,
          });
        }
      }, 3400);
      cleanups.push(() => {
        clearInterval(heroTimer);
        gsap.killTweensOf("[data-rotating], .mosaic-tile");
        gsap.set("[data-rotating], .mosaic-tile", { clearProps: "all" });
      });
      if (matchMedia("(pointer:fine)").matches) {
        const halo = $(".cursor-glow");
        const x = gsap.quickTo(halo, "x", {
          duration: 0.17,
          ease: "power2.out",
        });
        const y = gsap.quickTo(halo, "y", {
          duration: 0.17,
          ease: "power2.out",
        });
        const move = (e) => {
          halo.style.opacity = "1";
          x(e.clientX);
          y(e.clientY);
        };
        addEventListener("pointermove", move, { passive: true });
        cleanups.push(() => {
          removeEventListener("pointermove", move);
          halo.style.opacity = "0";
        });
      }
      let refreshTimer = setTimeout(() => ScrollTrigger.refresh(), 300);
      cleanups.push(() => clearTimeout(refreshTimer));
      return () => cleanups.forEach((fn) => fn());
    });
  }
  const motionButton = $(".motion-toggle");
  motionButton.addEventListener("click", () => {
    motionPaused = !motionPaused;
    motionButton.setAttribute("aria-pressed", String(motionPaused));
    motionButton.innerHTML = motionPaused
      ? 'Resume motion <span aria-hidden="true">▷</span>'
      : 'Pause motion <span aria-hidden="true">Ⅱ</span>';
    document.documentElement.classList.toggle("motion-paused", motionPaused);
    configureMotion();
  });
  reduced.addEventListener("change", () => {
    if (reduced.matches)
      $$(".creator-note-copy,.tour-popover,.demo-screen>img").forEach((el) =>
        el.getAnimations().forEach((a) => a.cancel()),
      );
  });

  // Real screenshots, not a simulated messaging service.
  const demoImage = $("#demo-image");
  const demoRoot = demoImage.dataset.assetRoot;
  const descriptions = {
    "chat-dark.webp":
      "Alam Talk dark-mode demo with messages, replies and attachments",
    "accounts-700.webp":
      "Alam Talk demo account switcher with separate linked accounts",
    "call-700.webp": "Alam Talk demo video call with device controls",
    "chat-light.webp": "Alam Talk demo in the light desktop theme",
  };
  const tours = [
    [
      "Your conversations",
      "Search, share a file or reply with context. This is a real screenshot using demo conversations.",
      "chat-dark.webp",
    ],
    [
      "Your numbers, kept separate",
      "Switch between linked accounts. Each keeps its own session, archive and cached files.",
      "accounts-700.webp",
    ],
    [
      "A call, on your desktop",
      "Pick a microphone, speaker or camera. Group calling is experimental.",
      "call-700.webp",
    ],
    [
      "Make it your own",
      "Use light mode, dark mode or custom colors. This is a screenshot tour, not a live WhatsApp connection.",
      "chat-light.webp",
    ],
  ];
  let tourIndex = 0;
  let tourActive = false;
  function selectDemo(name) {
    $$(".demo-tabs [data-demo]").forEach((b) =>
      b.setAttribute("aria-pressed", String(b.dataset.demo === name)),
    );
    demoImage.src = demoRoot + name;
    demoImage.alt = descriptions[name];
    if (!reduced.matches && !motionPaused)
      demoImage.animate([{ opacity: 0.5 }, { opacity: 1 }], {
        duration: 250,
        easing: "ease-out",
      });
  }
  function drawTour() {
    const [title, copy, image] = tours[tourIndex];
    selectDemo(image);
    $("[data-tour-count]").textContent = tourIndex + 1 + " of " + tours.length;
    $("[data-tour-title]").textContent = title;
    $("[data-tour-copy]").textContent = copy;
    $(".tour-back").disabled = tourIndex === 0;
    $(".tour-next").textContent =
      tourIndex === tours.length - 1 ? "Done" : "Next →";
  }
  $$(".demo-tabs [data-demo]").forEach((button) =>
    button.addEventListener("click", () => {
      selectDemo(button.dataset.demo);
      if (tourActive) {
        tourIndex = tours.findIndex((t) => t[2] === button.dataset.demo);
        drawTour();
      }
    }),
  );
  function closeTour() {
    tourActive = false;
    $(".tour-popover").hidden = true;
    $(".show-tour").focus();
  }
  $(".show-tour").addEventListener("click", () => {
    tourActive = true;
    tourIndex = 0;
    $(".tour-popover").hidden = false;
    drawTour();
    $(".close-tour").focus();
  });
  $(".close-tour").addEventListener("click", closeTour);
  $(".tour-next").addEventListener("click", () => {
    if (tourIndex === tours.length - 1) {
      closeTour();
      return;
    }
    tourIndex++;
    drawTour();
  });
  $(".tour-back").addEventListener("click", () => {
    if (tourIndex > 0) {
      tourIndex--;
      drawTour();
    }
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && tourActive) closeTour();
  });

  const notes = [
    [
      "I got tired of waiting.",
      "I use these tools too. When something slows me down, I don’t want another corporate promise. I want a fix. Alam Talk is my way of doing something about it.",
    ],
    [
      "I’m keeping the source open.",
      "You should be able to see how the software you use works. If something needs fixing, we can talk about it, work on it and share the improvement with everyone.",
    ],
    [
      "You’re invited to build with me.",
      "I’m Muzammil Alam. This started with the desktop experience I wanted, but it doesn’t have to end there. Bring your ideas, your bug reports and your own way of making it better.",
    ],
  ];
  let noteIndex = 0;
  function changeNote(direction) {
    if (window.AlamMotion?.isNoteBusy()) return;
    noteIndex = (noteIndex + direction + notes.length) % notes.length;
    const commit = () => {
      $("[data-note-title]").textContent = notes[noteIndex][0];
      $("[data-note-body]").textContent = notes[noteIndex][1];
      $("[data-note-count]").textContent = "0" + (noteIndex + 1) + "/03";
    };
    if (window.AlamMotion && !reduced.matches && !motionPaused) {
      window.AlamMotion.swapNote(direction, commit);
      return;
    }
    commit();
    if (!reduced.matches && !motionPaused)
      $(".creator-note-copy").animate(
        [
          { transform: "translateX(" + direction * 15 + "px)", opacity: 0.4 },
          { transform: "translateX(0)", opacity: 1 },
        ],
        { duration: 400, easing: "cubic-bezier(.22,1,.36,1)" },
      );
  }
  $("[data-note-prev]").addEventListener("click", () => changeNote(-1));
  $("[data-note-next]").addEventListener("click", () => changeNote(1));

  $$(".faq-list details").forEach((details) =>
    details.addEventListener("toggle", () => {
      if (window.AlamMotion) return;
      if (details.open) {
        if (!reduced.matches && !motionPaused)
          details.querySelector("div").animate(
            [
              { transform: "translateY(-8px)", opacity: 0.5 },
              { transform: "translateY(0)", opacity: 1 },
            ],
            { duration: 300, easing: "ease-out" },
          );
        if (window.ScrollTrigger) ScrollTrigger.refresh();
      }
    }),
  );

  const downloadSection = $("#download");
  const releaseBase = "https://github.com/Omnicode786/alam-ki-chats/releases/";
  const initialTag = downloadSection.dataset.releaseTag;
  let release = {
    tag_name: initialTag,
    html_url: releaseBase + "tag/" + encodeURIComponent(initialTag),
    assets: [
      { name: "AlamTalk-Setup-x64.exe", size: Number(downloadSection.dataset.installerSize) },
      { name: "AlamTalk-Portable-x64.zip", size: Number(downloadSection.dataset.portableSize) },
    ].map((asset) => ({
      ...asset,
      browser_download_url: releaseBase + "download/" + encodeURIComponent(initialTag) + "/" + asset.name,
    })),
  };
  let downloadFormat = "installer";
  const releaseLink = $(".release-link");
  function renderDownload() {
    $$("[data-format]").forEach((button) =>
      button.setAttribute(
        "aria-pressed",
        String(button.dataset.format === downloadFormat),
      ),
    );
    const filename =
      downloadFormat === "installer"
        ? "AlamTalk-Setup-x64.exe"
        : "AlamTalk-Portable-x64.zip";
    const asset = release.assets.find((asset) => asset.name === filename);
    const versionMatch = /^v?0\.0\.(\d+)$/.exec(release.tag_name);
    const version = versionMatch
      ? "0.0." + String(Number(versionMatch[1])).padStart(2, "0")
      : downloadSection.dataset.version;
    const safe = asset?.browser_download_url?.startsWith(
      "https://github.com/Omnicode786/alam-ki-chats/releases/download/",
    );
    releaseLink.href = safe
      ? asset.browser_download_url
      : releaseBase;
    releaseLink.querySelector(".pill-label").textContent = safe
      ? downloadFormat === "installer"
        ? "Download " + version
        : "Download portable " + version
      : "View releases";
    releaseLink.setAttribute("aria-label", "Download Alam Talk " + version + " for Windows x64, " + downloadFormat);
    $$(".download-version").forEach((element) => { element.textContent = version; });
    const notes = $(".release-notes-link");
    if (release.html_url?.startsWith(releaseBase + "tag/")) notes.href = release.html_url;
    const portable = release.assets.find((item) => item.name === "AlamTalk-Portable-x64.zip");
    if (portable?.browser_download_url?.startsWith(releaseBase + "download/")) {
      $(".portable-download-link").href = portable.browser_download_url;
    }
    if (safe) {
      const size = Number.isFinite(asset.size) && asset.size > 0
        ? " · " + (asset.size / 1048576).toFixed(1) + " MiB"
        : "";
      $(".release-status").textContent =
        "Version " + version + " · Windows x64" + size + ". " +
        (downloadFormat === "installer"
          ? "Install Alam Talk for your Windows user account."
          : "Unzip the complete folder and run AlamTalk.exe.");
    }
  }
  $$("[data-format]").forEach((button) =>
    button.addEventListener("click", () => {
      downloadFormat = button.dataset.format;
      renderDownload();
    }),
  );
  renderDownload();
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 5000);
  fetch(
    "https://api.github.com/repos/Omnicode786/alam-ki-chats/releases/latest",
    {
      signal: controller.signal,
      headers: { Accept: "application/vnd.github+json" },
    },
  )
    .then((response) => {
      if (!response.ok) throw Error("No published release");
      return response.json();
    })
    .then((data) => {
      const required = ["AlamTalk-Setup-x64.exe", "AlamTalk-Portable-x64.zip", "checksums.txt", "checksums.txt.sig"];
      if (data.draft || data.prerelease || !/^v?0\.0\.\d+$/.test(data.tag_name) ||
          !Array.isArray(data.assets) || !required.every((name) =>
            data.assets.some((asset) => asset.name === name &&
              asset.browser_download_url?.startsWith(releaseBase + "download/")))) return;
      release = data;
      renderDownload();
    })
    .catch(() => {})
    .finally(() => clearTimeout(timeout));

  configureMotion();
  addEventListener(
    "pagehide",
    () => {
      if (media) media.revert();
      controller.abort();
    },
    { once: true },
  );
})();
