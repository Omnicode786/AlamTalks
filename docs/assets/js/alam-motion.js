(() => {
  "use strict";
  const $ = (s) => document.querySelector(s);
  const $$ = (s) => [...document.querySelectorAll(s)];
  const palette = [
    "#bce6fa",
    "#9ec3d5",
    "#fa8e66",
    "#c4f041",
    "#e0f661",
    "#aac2aa",
    "#f3bd77",
  ];
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  let userPaused = false;
  let noteBusy = false;
  let noteTween;
  const shapePaths = [
    "M0 0H100V100H0Z",
    "M50 0C78 0 100 22 100 50S78 100 50 100 0 78 0 50 22 0 50 0Z",
    "M0 0H100L0 100Z",
    "M50 0 100 50 50 100 0 50Z",
    "M0 100V50C0 22 22 0 50 0S100 22 100 50V100Z",
    "M0 100C0 45 45 0 100 0 100 55 55 100 0 100Z",
    "M0 0H100V45C100 76 76 100 45 100H0Z",
  ];
  const listen = (el, event, handler, cleanups, options) => {
    el.addEventListener(event, handler, options);
    cleanups.push(() => el.removeEventListener(event, handler, options));
  };

  function createFluidGrid() {
    const canvas = document.createElement("canvas");
    canvas.className = "motion-grid";
    canvas.setAttribute("aria-hidden", "true");
    document.body.prepend(canvas);
    const gl = canvas.getContext("webgl", {
      alpha: true,
      premultipliedAlpha: false,
      antialias: false,
      depth: false,
      powerPreference: "low-power",
    });
    if (!gl) {
      canvas.remove();
      return () => {};
    }
    const vertex =
      "attribute vec2 position; void main(){gl_Position=vec4(position,0.,1.);}";
    const fragment = `
      precision mediump float;
      uniform vec2 u_size;
      uniform float u_dpr;
      uniform float u_time;
      uniform vec3 u_points[12];
      uniform vec2 u_bands[8];
      void main(){
        vec2 p=gl_FragCoord.xy/u_dpr;
        p.y=u_size.y-p.y;
        float field=0.;
        vec2 bend=vec2(0.);
        for(int i=0;i<12;i++){
          vec2 d=p-u_points[i].xy;
          float a=exp(-dot(d,d)/5500.)*u_points[i].z;
          field+=a;
          bend+=vec2(d.y,-d.x)*a*.055;
        }
        vec2 w=p+bend;
        float band=0.;
        for(int i=0;i<8;i++)band=max(band,step(u_bands[i].x,p.y)*step(p.y,u_bands[i].y));
        vec2 f=abs(fract(w/36.-.5)-.5)*36.;
        float grid=1.-smoothstep(.45,1.05,min(f.x,f.y));
        vec3 ink=mix(vec3(.87,.71,.77),vec3(.30,.64,.88),clamp(field*.6,0.,1.));
        float glow=clamp(field*.065,0.,.16);
        float alpha=clamp(grid*.18*band+glow,0.,.35);
        gl_FragColor=vec4(ink,alpha);
      }`;
    function shader(type, source) {
      const sh = gl.createShader(type);
      gl.shaderSource(sh, source);
      gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
        gl.deleteShader(sh);
        return null;
      }
      return sh;
    }
    const vs = shader(gl.VERTEX_SHADER, vertex),
      fs = shader(gl.FRAGMENT_SHADER, fragment);
    if (!vs || !fs) {
      canvas.remove();
      return () => {};
    }
    const program = gl.createProgram();
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      canvas.remove();
      return () => {};
    }
    gl.useProgram(program);
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
      gl.STATIC_DRAW,
    );
    const position = gl.getAttribLocation(program, "position");
    gl.enableVertexAttribArray(position);
    gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
    const uniforms = Object.fromEntries(
      ["u_size", "u_dpr", "u_time", "u_points", "u_bands"].map((name) => [
        name,
        gl.getUniformLocation(program, name),
      ]),
    );
    const points = Array.from({ length: 12 }, () => ({
      x: -1000,
      y: -1000,
      t: 0,
    }));
    const regions = $$(
      ".intro,.folders-section,.download-section,.roadmap-section,.contribute-section,.notes-stage",
    );
    const bandData = new Float32Array(16);
    let cursor = 0,
      frame = 0,
      disposed = false;
    let lastMove = 0;
    let renderDpr = Math.min(devicePixelRatio || 1, 1.25),
      lastDraw = 0,
      slowFrames = 0;
    function resize() {
      const dpr = renderDpr;
      canvas.width = Math.round(innerWidth * dpr);
      canvas.height = Math.round(innerHeight * dpr);
      canvas.style.width = innerWidth + "px";
      canvas.style.height = innerHeight + "px";
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.uniform2f(uniforms.u_size, innerWidth, innerHeight);
      gl.uniform1f(uniforms.u_dpr, dpr);
      request();
    }
    function draw(now) {
      frame = 0;
      if (disposed || document.hidden) return;
      const elapsed = now - lastDraw;
      lastDraw = now;
      slowFrames =
        elapsed > 24 && elapsed < 80
          ? slowFrames + 1
          : Math.max(0, slowFrames - 1);
      if (slowFrames >= 6 && renderDpr > 0.65) {
        renderDpr = Math.max(0.65, renderDpr * 0.8);
        slowFrames = 0;
        resize();
      }
      const data = new Float32Array(36);
      let moving = false;
      points.forEach((point, i) => {
        const strength = Math.max(0, 1 - (now - point.t) / 1400);
        data[i * 3] = point.x;
        data[i * 3 + 1] = point.y;
        data[i * 3 + 2] = strength;
        if (strength > 0) moving = true;
      });
      bandData.fill(-10000);
      regions.forEach((region, i) => {
        const rect = region.getBoundingClientRect();
        bandData[i * 2] = rect.top;
        bandData[i * 2 + 1] = rect.bottom;
      });
      gl.uniform3fv(uniforms.u_points, data);
      gl.uniform2fv(uniforms.u_bands, bandData);
      gl.uniform1f(uniforms.u_time, now / 1000);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
      if (moving && !frame) frame = requestAnimationFrame(draw);
    }
    function request() {
      if (!frame && !disposed) frame = requestAnimationFrame(draw);
    }
    function pointer(event) {
      const now = performance.now();
      if (now - lastMove > 20) {
        points[cursor] = { x: event.clientX, y: event.clientY, t: now };
        cursor = (cursor + 1) % points.length;
        lastMove = now;
      }
      request();
    }
    addEventListener("pointermove", pointer, { passive: true });
    addEventListener("scroll", request, { passive: true });
    addEventListener("resize", resize);
    canvas.addEventListener("webglcontextlost", (event) => {
      event.preventDefault();
      canvas.style.display = "none";
      document.documentElement.classList.remove("has-fluid-grid");
    });
    document.documentElement.classList.add("has-fluid-grid");
    resize();
    return () => {
      disposed = true;
      cancelAnimationFrame(frame);
      removeEventListener("pointermove", pointer);
      removeEventListener("scroll", request);
      removeEventListener("resize", resize);
      gl.deleteBuffer(buffer);
      gl.deleteProgram(program);
      gl.deleteShader(vs);
      gl.deleteShader(fs);
      canvas.remove();
      document.documentElement.classList.remove("has-fluid-grid");
    };
  }

  function setupHero(cleanups, desktop, context) {
    const tiles = $$(".mosaic-tile");
    const originals = tiles.map((tile) => ({
      tile,
      html: tile.innerHTML,
      className: tile.className,
    }));
    tiles.forEach((tile, i) => {
      tile.className = "mosaic-tile";
      const ns = "http://www.w3.org/2000/svg";
      const svg = document.createElementNS(ns, "svg");
      svg.setAttribute("viewBox", "0 0 100 100");
      svg.classList.add("mosaic-vector");
      const path = document.createElementNS(ns, "path");
      path.setAttribute("d", shapePaths[(i * 5 + 3) % shapePaths.length]);
      path.setAttribute(
        "fill",
        palette[(i * 3 + Math.floor(i / 4)) % palette.length],
      );
      svg.append(path);
      if (i === 16) {
        const logo = document.createElementNS(ns, "g");
        logo.innerHTML = originals[i].html;
        logo.setAttribute("transform", "translate(15 15) scale(.7)");
        logo.classList.add("travel-symbol");
        svg.append(logo);
        path.setAttribute("d", shapePaths[1]);
        path.setAttribute("fill", palette[2]);
      }
      tile.replaceChildren(svg);
    });
    cleanups.push(() =>
      originals.forEach(({ tile, html, className }) => {
        tile.innerHTML = html;
        tile.className = className;
        gsap.set(tile, { clearProps: "all" });
      }),
    );
    gsap.from(".mosaic-vector", {
      scale: 0.6,
      rotation: (i) => (i % 2 ? 18 : -18),
      duration: 1.15,
      stagger: { amount: 0.35, from: "center" },
      ease: "power4.out",
      clearProps: "transform",
    });
    if (window.SplitText) {
      const split = SplitText.create(".hero-heading h1", {
        type: "lines",
        mask: "lines",
        autoSplit: false,
      });
      gsap.from(split.lines, {
        yPercent: 105,
        duration: 1.1,
        stagger: 0.08,
        ease: "power4.out",
        onComplete: () => split.revert(),
      });
      cleanups.push(() => split.revert());
    }
    let heroVisible = true;
    const io = new IntersectionObserver((entries) => {
      heroVisible = entries[0].isIntersecting;
    });
    io.observe($(".mosaic-stage"));
    cleanups.push(() => io.disconnect());
    let headlineIndex = 0;
    let cycles = 0;
    context.add("cycleHero", () => {
      if (!heroVisible || document.hidden || scrollY > 220) return;
      const seed = Math.floor(performance.now() / 1300);
      if (++cycles % 3 === 0) {
        const label = $("[data-rotating]");
        const labels = [
          "your conversations",
          "your calls home",
          "your group chats",
          "your shared moments",
        ];
        headlineIndex = (headlineIndex + 1) % labels.length;
        gsap.to(label, {
          yPercent: -110,
          duration: 0.35,
          ease: "power2.in",
          onComplete: () => {
            label.textContent = labels[headlineIndex];
            gsap.fromTo(
              label,
              { yPercent: 110 },
              { yPercent: 0, duration: 0.8, ease: "power4.out" },
            );
          },
        });
      }
      for (let j = 0; j < 8; j++) {
        const i = (seed * 7 + j * 5) % tiles.length;
        if (i === 16) continue;
        const path = tiles[i].querySelector("path");
        const config = {
          fill: palette[(seed + j) % palette.length],
          duration: 1.15,
          ease: "power3.inOut",
          overwrite: "auto",
        };
        if (window.MorphSVGPlugin)
          config.morphSVG = shapePaths[(seed + j * 3) % shapePaths.length];
        gsap.to(path, config);
      }
    });
    const timer = setInterval(() => context.cycleHero(), 1450);
    cleanups.push(() => clearInterval(timer));
    tiles.forEach((tile, i) => {
      const enter = () => {
        if (scrollY > 200) return;
        context.add(() =>
          gsap.to(tile.querySelector("path"), {
            fill: palette[(i + 2) % palette.length],
            duration: 0.55,
            ease: "power2.out",
          }),
        );
      };
      listen(tile, "pointerenter", enter, cleanups);
    });
    if (desktop) {
      document.documentElement.classList.add("hero-travel");
      cleanups.push(() =>
        document.documentElement.classList.remove("hero-travel"),
      );
      const moving = [2, 5, 9, 13, 20, 24, 28, 31];
      const main = tiles[16];
      function offset(i, angle, radius) {
        const grid = $(".mosaic").getBoundingClientRect();
        const size = grid.width / 12;
        const target = $(".orbit-center").getBoundingClientRect();
        const orbit = $(".orbit-art");
        const targetWidth =
          ($(".orbit-center").offsetWidth *
            orbit.getBoundingClientRect().width) /
          orbit.offsetWidth;
        return {
          x:
            target.left +
            target.width / 2 +
            Math.sin(angle) * radius -
            (grid.left + ((i % 12) + 0.5) * size),
          y:
            target.top +
            scrollY +
            target.height / 2 +
            Math.cos(angle) * radius -
            (grid.top + scrollY + (Math.floor(i / 12) + 0.5) * size),
          scale: (i === 16 ? targetWidth : 62) / size,
        };
      }
      gsap.set(".orbit-center,.orbit-item", { opacity: 0, scale: 0.25 });
      const travel = gsap.timeline({
        scrollTrigger: {
          trigger: ".mosaic-stage",
          start: "top top+=240",
          endTrigger: ".intro",
          end: "center center",
          scrub: 0.75,
          invalidateOnRefresh: true,
        },
      });
      const retiring = tiles.filter((_, i) => i !== 16 && !moving.includes(i));
      travel.to(
        retiring,
        {
          opacity: 0,
          scale: 0.15,
          stagger: { amount: 0.1, from: "edges" },
          duration: 0.5,
          ease: "power2.in",
        },
        0,
      );
      travel.to(
        main,
        {
          x: () => offset(16, 0, 0).x,
          y: () => offset(16, 0, 0).y,
          scale: () => offset(16, 0, 0).scale,
          rotation: 360,
          duration: 1.1,
          ease: "power2.inOut",
        },
        0,
      );
      moving.forEach((i, j) => {
        const a = (j * Math.PI) / 4;
        travel.to(
          tiles[i],
          {
            x: () => offset(i, a, 116).x,
            y: () => offset(i, a, 116).y,
            scale: () => offset(i, a, 116).scale,
            rotation: (j % 2 ? 1 : -1) * 180,
            duration: 1.05,
            ease: "power2.inOut",
          },
          j * 0.018,
        );
      });
      travel.to(
        [main, ...moving.map((i) => tiles[i])],
        { opacity: 0, duration: 0.2 },
        0.95,
      );
      travel.to(
        ".orbit-center,.orbit-item",
        {
          opacity: 1,
          scale: 1,
          stagger: 0.018,
          duration: 0.35,
          ease: "back.out(1.2)",
        },
        0.9,
      );
      travel.to(
        ".frame-label,.mosaic-frame>.corner",
        { opacity: 0.1, duration: 0.5 },
        0.15,
      );
    }
    const orbit = gsap.timeline({ repeat: -1 });
    orbit
      .to(".orbit-item", {
        rotation: (i) => (i % 2 ? 8 : -8),
        y: (i) => (i % 2 ? 3 : -3),
        duration: 2.8,
        stagger: { amount: 0.4 },
        ease: "sine.inOut",
      })
      .to(".orbit-item", {
        rotation: (i) => (i % 2 ? -8 : 8),
        y: (i) => (i % 2 ? -3 : 3),
        duration: 2.8,
        stagger: { amount: 0.4 },
        ease: "sine.inOut",
      });
    const orbitIO = new IntersectionObserver((entries) => {
      entries[0].isIntersecting ? orbit.play() : orbit.pause();
    });
    orbitIO.observe($(".orbit-art"));
    cleanups.push(() => orbitIO.disconnect());
    gsap.to(".intro-content", {
      filter: "blur(13px)",
      opacity: 0.25,
      ease: "none",
      scrollTrigger: {
        trigger: ".problem-scene",
        start: "top 80%",
        end: "top 10%",
        scrub: 0.6,
      },
    });
    let introWords;
    if (window.SplitText) {
      introWords = SplitText.create(".intro-content h2", {
        type: "lines,words",
        mask: "lines",
        aria: "none",
      });
      cleanups.push(() => introWords.revert());
    }
    gsap.from(introWords ? introWords.words : ".intro-content h2", {
      yPercent: introWords ? 110 : 0,
      y: introWords ? 0 : 55,
      stagger: introWords ? 0.025 : 0,
      duration: 0.95,
      ease: "power4.out",
      scrollTrigger: {
        trigger: ".intro-content h2",
        start: "top 55%",
        toggleActions: "play none none reverse",
      },
    });
  }

  function setupFeatureIcons(cleanups, context) {
    const fine = matchMedia(
      "(min-width:1024px) and (hover: hover) and (pointer: fine)",
    ).matches;
    const entries = [];
    const observer = new IntersectionObserver(
      (changes) =>
        changes.forEach((change) => {
          const entry = entries.find((item) => item.card === change.target);
          if (entry) {
            entry.visible = change.isIntersecting;
            change.isIntersecting && !document.hidden
              ? entry.loop.play()
              : entry.loop.pause();
          }
        }),
      { rootMargin: "60px" },
    );
    $$(".feature-tile").forEach((card, index) => {
      const svg = card.querySelector("svg");
      const parts = [...svg.children].filter(
        (el) => el.tagName.toLowerCase() !== "defs",
      );
      const tl = gsap.timeline({
        repeat: -1,
        repeatDelay: 0.15,
        paused: true,
        defaults: { ease: "sine.inOut" },
      });
      gsap.set(parts, { transformOrigin: "50% 50%", transformBox: "fill-box" });
      const mode = index % 12;
      if (mode === 0) {
        tl.to(
          parts,
          {
            scaleX: (i) => 1 + (i % 2 ? 0.35 : -0.2),
            x: (i) => Math.sin(i) * 8,
            duration: 1.4,
            stagger: { amount: 0.3 },
          },
          0,
        ).to(
          parts,
          { scaleX: 1, x: 0, duration: 1.4, stagger: { amount: 0.3 } },
          1.4,
        );
      } else if (mode === 1) {
        tl.to(parts, { rotation: 90, duration: 1.8, ease: "power3.inOut" })
          .to(parts, { rotation: 180, duration: 1.8, ease: "power3.inOut" })
          .to(parts, { rotation: 360, duration: 2, ease: "power3.inOut" });
      } else if (mode === 2) {
        tl.to(parts, { rotation: 26, scaleX: 0.82, duration: 1.5 })
          .to(parts, { rotation: -20, scaleX: 1, duration: 1.5 })
          .to(parts, { rotation: 0, duration: 1.1 });
      } else if (mode === 3) {
        tl.to(parts, {
          x: (i) => (i % 2 ? 1 : -1) * 13,
          scaleX: (i) => (i % 2 ? 0.8 : 1.1),
          duration: 1.3,
          stagger: 0.15,
        }).to(parts, { x: 0, scaleX: 1, duration: 1.3, stagger: 0.15 });
      } else if (mode === 4) {
        tl.to(parts, {
          y: (i) => (i % 2 ? -8 : 6),
          rotation: (i) => (i % 2 ? 5 : -5),
          duration: 1.8,
          stagger: 0.08,
        }).to(parts, { y: 0, rotation: 0, duration: 1.8, stagger: 0.08 });
      } else if (mode === 5) {
        tl.to(parts, { x: -24, scaleX: 0.8, duration: 1.2 })
          .to(parts, { x: 10, scaleX: 1.1, duration: 1.4 })
          .to(parts, { x: 0, scaleX: 1, duration: 1.1 });
      } else if (mode === 6) {
        tl.to(parts, {
          scaleY: (i) => 0.35 + (i % 3) * 0.3,
          duration: 0.75,
          stagger: 0.09,
        }).to(parts, { scaleY: 1, duration: 0.9, stagger: 0.09 });
      } else if (mode === 7) {
        tl.to(parts, {
          x: (i) => (i % 2 ? 8 : -8),
          y: (i) => (i % 2 ? 5 : -5),
          duration: 1.5,
          stagger: 0.12,
        }).to(parts, { x: 0, y: 0, duration: 1.5, stagger: 0.12 });
      } else if (mode === 8) {
        tl.to(parts, {
          rotation: (i) => (i % 2 ? 90 : -90),
          scale: (i) => (i % 3 ? 0.8 : 1),
          duration: 1.2,
          stagger: { amount: 0.55, from: "center" },
        }).to(parts, {
          rotation: 0,
          scale: 1,
          duration: 1.3,
          stagger: { amount: 0.4, from: "edges" },
        });
      } else if (mode === 9) {
        tl.to(parts, { scaleX: 0.8, rotation: -10, duration: 1.2 }).to(parts, {
          scaleX: 1,
          rotation: 0,
          duration: 1.4,
          ease: "back.out(1.3)",
        });
      } else if (mode === 10) {
        tl.to(parts, { scaleY: 0.8, y: -5, duration: 1.4 }).to(parts, {
          scaleY: 1,
          y: 0,
          duration: 1.6,
        });
      } else {
        tl.to(
          parts,
          {
            x: (i) => (i % 2 ? 7 : 0),
            scaleY: (i) => (i % 2 ? 0.35 : 1),
            duration: 0.35,
          },
          0,
        )
          .to(parts, { x: 0, scaleY: 1, duration: 0.5 }, 0.5)
          .to({}, { duration: 1.8 });
      }
      tl.progress((index * 0.137) % 1).pause();
      const entry = { card, loop: tl, visible: false };
      entries.push(entry);
      observer.observe(card);
      if (fine) {
        const p = card.querySelector("p");
        let split;
        let desc;
        if (window.SplitText) {
          split = SplitText.create(p, {
            type: "words",
            mask: "words",
            autoSplit: false,
            aria: "none",
          });
          gsap.set(split.words, { yPercent: 110 });
          desc = gsap.timeline({ paused: true }).to(split.words, {
            yPercent: 0,
            duration: 0.8,
            stagger: 0.03,
            ease: "power4.out",
          });
          cleanups.push(() => split.revert());
        }
        const originalColor = getComputedStyle(card).backgroundColor;
        const hoverColor = palette[(index + 2) % palette.length];
        function enter() {
          context.add(() => {
            card.classList.add("motion-hover");
            if (desc) desc.timeScale(1).play();
            gsap.to(card, {
              backgroundColor: hoverColor,
              duration: 0.7,
              ease: "power2.inOut",
              overwrite: "auto",
            });
          });
        }
        function leave() {
          context.add(() => {
            if (desc) desc.timeScale(1.6).reverse();
            gsap.to(card, {
              backgroundColor: originalColor,
              duration: 0.7,
              ease: "power2.inOut",
              overwrite: "auto",
              onComplete: () => card.classList.remove("motion-hover"),
            });
          });
        }
        listen(card, "pointerenter", enter, cleanups);
        listen(card, "pointerleave", leave, cleanups);
        listen(card, "focus", enter, cleanups);
        listen(card, "blur", leave, cleanups);
        cleanups.push(() => card.classList.remove("motion-hover"));
      }
      if (matchMedia("(min-width:1024px)").matches) {
        ScrollTrigger.create({
          trigger: card,
          start: "top 94%",
          once: true,
          onEnter: () =>
            context.add(() => {
              gsap.fromTo(
                card,
                { rotationX: -55, z: -180, opacity: 0.25 },
                {
                  rotationX: 0,
                  z: 0,
                  opacity: 1,
                  duration: 0.9,
                  delay: (index % 3) * 0.05,
                  ease: "power3.out",
                  clearProps: "transform,opacity",
                },
              );
            }),
        });
      }
    });
    const visibility = () =>
      entries.forEach((entry) => {
        document.hidden || !entry.visible
          ? entry.loop.pause()
          : entry.loop.play();
      });
    listen(document, "visibilitychange", visibility, cleanups);
    cleanups.push(() => {
      observer.disconnect();
      entries.forEach(({ loop }) => loop.kill());
    });
  }

  function setupHighlights(cleanups, desktop) {
    const cards = $$(".highlight-card");
    cards.forEach((card, index) => {
      const image = card.querySelector(".picture-glass");
      gsap.fromTo(
        image,
        { y: 22, rotation: index % 2 ? 4 : -4 },
        {
          y: -15,
          rotation: index % 2 ? -1 : 1,
          ease: "none",
          scrollTrigger: {
            trigger: card,
            start: "top bottom",
            end: "bottom top",
            scrub: 0.75,
          },
        },
      );
    });
    if (!desktop) return;
    $(".highlight-stack").classList.add("stack-motion");
    cleanups.push(() => $(".highlight-stack").classList.remove("stack-motion"));
    const last = cards.at(-1);
    cards.forEach((card, i) => {
      card.style.setProperty("--card-order", i);
      if (card === last) return;
      gsap.to(card, {
        scale: 0.82 + i * 0.032,
        rotationX: -8,
        "--depth-shade": 0.21 - i * 0.025,
        ease: "none",
        scrollTrigger: {
          trigger: card,
          start: () => "top " + parseFloat(getComputedStyle(card).top),
          endTrigger: last,
          end: () => "top " + parseFloat(getComputedStyle(last).top),
          scrub: true,
          invalidateOnRefresh: true,
        },
      });
    });
  }

  function setupRoadmap(cleanups, desktop) {
    if (!desktop) return;
    const stage = $(".roadmap-cards");
    const cards = $$(".roadmap-card");
    stage.classList.add("sphere-roadmap");
    cleanups.push(() => {
      stage.classList.remove("sphere-roadmap");
      gsap.set(cards, { clearProps: "transform" });
    });
    const state = { progress: 0 };
    const set = cards.map((card) => (value) => {
      card.style.transform = value;
    });
    function render() {
      const radius = Math.min(innerWidth * 0.56, 850);
      const sweep = 0.72 - state.progress * 1.44;
      cards.forEach((card, i) => {
        const angle = (i - 1) * 0.72 + sweep;
        const x = Math.sin(angle) * radius - card.offsetWidth / 2;
        const y = (1 - Math.cos(angle)) * radius * 0.48;
        const scale = 0.83 + 0.17 * Math.cos(angle);
        set[i](
          "translate3d(" +
            x +
            "px," +
            y +
            "px," +
            Math.cos(angle) * 80 +
            "px) rotate(" +
            angle * 36 +
            "deg) scale(" +
            scale +
            ")",
        );
      });
    }
    render();
    gsap.to(state, {
      progress: 1,
      ease: "none",
      onUpdate: render,
      scrollTrigger: {
        trigger: ".roadmap-section",
        start: "top top",
        end: "bottom bottom",
        scrub: 0.8,
        invalidateOnRefresh: true,
        onRefresh: render,
      },
    });
    listen(
      stage,
      "keydown",
      (event) => {
        if (!["ArrowLeft", "ArrowRight"].includes(event.key)) return;
        event.preventDefault();
        const next = Math.max(
          0,
          Math.min(
            1,
            state.progress + (event.key === "ArrowRight" ? 0.5 : -0.5),
          ),
        );
        const trigger = ScrollTrigger.getAll().find(
          (t) => t.trigger === $(".roadmap-section"),
        );
        if (trigger)
          window.scrollTo({
            top: trigger.start + (trigger.end - trigger.start) * next,
            behavior: "smooth",
          });
      },
      cleanups,
    );
  }

  function setupDevelopers(cleanups) {
    const host = $(".outro-pixels");
    const canvas = document.createElement("canvas");
    canvas.className = "developer-scene";
    canvas.setAttribute("aria-hidden", "true");
    host.append(canvas);
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      canvas.remove();
      return;
    }
    const width = 900,
      height = 620;
    canvas.width = width;
    canvas.height = height;
    let pointer = { x: 0.5, y: 0.5 };
    let frame = 0,
      visible = false;
    function rect(x, y, w, h, color) {
      ctx.fillStyle = color;
      ctx.fillRect(Math.round(x), Math.round(y), w, h);
    }
    function person(x, mirror, t, color) {
      ctx.save();
      ctx.translate(x, 160 + Math.sin(t * 1.4) * 4);
      ctx.scale(mirror, 1);
      const look = (pointer.x - 0.5) * 8;
      const lookY = (pointer.y - 0.5) * 5;
      // Chair, torso and arms are separate pieces of the same character rig.
      rect(-55, 155, 105, 165, "#9ec3d5");
      rect(-67, 200, 125, 18, "#8aa6bd");
      rect(-38, 105, 76, 123, color);
      rect(-53, 121, 22, 106, color);
      rect(32, 121, 22, 106, color);
      rect(-32, 28, 64, 78, "#f3bd77");
      rect(-40, 22, 80, 30, "#334b42");
      rect(-38, 43, 15, 50, "#334b42");
      rect(-18 + look, 63 + lookY, 6, 7, "#1c2824");
      rect(11 + look, 63 + lookY, 6, 7, "#1c2824");
      rect(-8 + look, 84 + lookY, 17, 4, "#b46d52");
      const hand = Math.sin(t * 8) * 3;
      rect(-50, 214, 55, 15, "#f3bd77");
      rect(6, 214 + hand, 58, 15, "#f3bd77");
      rect(-35, 315, 25, 92, "#537770");
      rect(12, 315, 25, 92, "#537770");
      rect(-44, 401, 40, 17, "#263f3c");
      rect(9, 401, 43, 17, "#263f3c");
      rect(-85, 231, 193, 16, "#c4f041");
      rect(-73, 247, 10, 155, "#6b938d");
      rect(84, 247, 10, 155, "#6b938d");
      rect(20, 136, 84, 65, "#f0f0f0");
      rect(29, 145, 66, 45, "#264b49");
      for (let r = 0; r < 4; r++)
        rect(
          36,
          151 + r * 8,
          25 + (r % 2) * 18,
          3,
          palette[(r + Math.floor(t)) % palette.length],
        );
      rect(56, 201, 10, 28, "#aac2aa");
      rect(37, 226, 47, 5, "#aac2aa");
      ctx.restore();
    }
    function draw(now) {
      frame = 0;
      if (!visible || document.hidden) return;
      const t = now / 1000;
      ctx.clearRect(0, 0, width, height);
      ctx.save();
      person(120, 1, t, "#aac2aa");
      person(780, -1, t + 0.8, "#c4f041");
      ctx.restore();
      // A sparse mosaic overlay gives the developer scene a woven, digital texture.
      for (let i = 0; i < 85; i++) {
        const x = (i * 131) % width;
        const y = (i * 77) % height;
        ctx.globalAlpha = 0.14;
        rect(x, y, 4, 4, "#ffffff");
      }
      ctx.globalAlpha = 1;
      frame = requestAnimationFrame(draw);
    }
    const io = new IntersectionObserver((entries) => {
      visible = entries[0].isIntersecting;
      if (visible && !frame) frame = requestAnimationFrame(draw);
    });
    io.observe(host);
    const move = (event) => {
      pointer = {
        x: event.clientX / innerWidth,
        y: event.clientY / innerHeight,
      };
    };
    listen(window, "pointermove", move, cleanups, { passive: true });
    listen(
      document,
      "visibilitychange",
      () => {
        if (!document.hidden && visible && !frame)
          frame = requestAnimationFrame(draw);
      },
      cleanups,
    );
    cleanups.push(() => {
      io.disconnect();
      cancelAnimationFrame(frame);
      canvas.remove();
    });
  }

  function setupDoodles(cleanups, context) {
    if (!matchMedia("(min-width:1024px)").matches) return;
    const host = $(".reason-grid");
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.classList.add("reason-doodles");
    svg.setAttribute("aria-hidden", "true");
    host.append(svg);
    const paths = [];
    for (let i = 0; i < 3; i++) {
      const p = document.createElementNS(ns, "path");
      p.setAttribute("fill", "none");
      p.setAttribute("stroke", "#131313");
      p.setAttribute("stroke-width", "1.4");
      p.setAttribute("stroke-linecap", "round");
      svg.append(p);
      paths.push(p);
    }
    function measure() {
      const box = host.getBoundingClientRect();
      svg.setAttribute("viewBox", "0 0 " + box.width + " " + box.height);
      const cells = $$(".reason-cell");
      const pairs = [
        [cells[0], cells[1]],
        [cells[2], cells[3]],
        [cells[1], $(".reason-summary")],
      ];
      pairs.forEach(([a, b], i) => {
        const first = a.getBoundingClientRect(),
          last = b.getBoundingClientRect();
        const x1 = first.right - box.left + 5,
          y1 = first.top - box.top + first.height * 0.48;
        const x2 = last.left - box.left - 5,
          y2 = last.top - box.top + last.height * 0.5;
        const delta = x2 - x1;
        paths[i].setAttribute(
          "d",
          "M" +
            x1 +
            " " +
            y1 +
            " C" +
            (x1 + delta * 0.3) +
            " " +
            (y1 - 40) +
            " " +
            (x2 - delta * 0.3) +
            " " +
            (y2 + 35) +
            " " +
            x2 +
            " " +
            y2,
        );
        const len = paths[i].getTotalLength();
        paths[i].style.strokeDasharray = len;
        paths[i].style.strokeDashoffset = len;
      });
    }
    measure();
    ScrollTrigger.addEventListener("refresh", measure);
    cleanups.push(() => {
      ScrollTrigger.removeEventListener("refresh", measure);
      svg.remove();
    });
    const timeline = gsap.timeline({
      repeat: -1,
      repeatDelay: 1.2,
      paused: true,
    });
    paths.forEach((path, i) => {
      timeline.to(
        path,
        { strokeDashoffset: 0, duration: 1.1, ease: "power2.inOut" },
        i * 0.4,
      );
      timeline.to(path, { opacity: 0.15, duration: 0.7 }, 2.8 + i * 0.2);
      timeline.set(
        path,
        { strokeDashoffset: () => path.getTotalLength(), opacity: 1 },
        4.2,
      );
    });
    const io = new IntersectionObserver((entries) =>
      entries[0].isIntersecting ? timeline.play() : timeline.pause(),
    );
    io.observe(host);
    cleanups.push(() => io.disconnect());
  }

  function setupConnectedScenes(cleanups, desktop, context) {
    const problem = gsap.timeline({
      scrollTrigger: {
        trigger: ".problem-scene",
        start: "top 80%",
        end: "bottom bottom",
        scrub: 0.65,
      },
    });
    problem.fromTo(
      ".problem-glass",
      { y: 150, scale: 0.94 },
      { y: 0, scale: 1, duration: 0.6, ease: "power2.out" },
      0,
    );
    problem.from(
      ".problem-glass>h2,.problem-glass>p",
      { y: 65, filter: "blur(9px)", duration: 0.45, ease: "power3.out" },
      0.15,
    );
    problem.from(
      ".problem-pills span",
      {
        y: 140,
        scale: 0.65,
        rotation: (i) => (i % 2 ? 1 : -1) * 10,
        filter: "blur(10px)",
        stagger: { amount: 0.24, from: "center" },
        duration: 0.65,
        ease: "back.out(1.15)",
      },
      0.25,
    );
    problem.to(
      ".problem-pills span",
      {
        y: (i) => (i % 2 ? 1 : -1) * 12,
        rotation: (i) => ((i % 3) - 1) * 4,
        stagger: 0.025,
        duration: 0.4,
      },
      0.9,
    );
    problem.to(".problem-glass", { y: -25, scale: 0.96, duration: 0.3 }, 1.25);
    const pills = gsap.to(".problem-pills span", {
      x: "+=4",
      duration: 1.8,
      stagger: { amount: 0.8, from: "random" },
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
      paused: true,
    });
    const problemIO = new IntersectionObserver((entries) =>
      entries[0].isIntersecting ? pills.play() : pills.pause(),
    );
    problemIO.observe($(".problem-glass"));
    cleanups.push(() => problemIO.disconnect());

    gsap.from(".demo-shell", {
      scale: 0.8,
      y: 120,
      rotationX: 10,
      transformPerspective: 1200,
      immediateRender: false,
      ease: "power3.out",
      scrollTrigger: {
        trigger: ".demo-scene",
        start: "top 75%",
        end: "center center",
        scrub: 0.8,
      },
    });
    gsap.from(".demo-backdrop span", {
      scale: 0.65,
      rotation: (i) => (i % 2 ? 10 : -10),
      stagger: 0.05,
      immediateRender: false,
      ease: "power3.out",
      scrollTrigger: {
        trigger: ".demo-scene",
        start: "top 75%",
        end: "center center",
        scrub: 0.8,
      },
    });
    $$(".reason-cell article").forEach((card, i) => {
      const t = gsap.timeline({ repeat: -1, repeatDelay: 0.3, paused: true });
      t.to(card.querySelector(".reason-icon"), {
        rotation: i % 2 ? 12 : -12,
        scale: 1.1,
        duration: 1.3,
        ease: "sine.inOut",
      }).to(card.querySelector(".reason-icon"), {
        rotation: i % 2 ? -12 : 12,
        scale: 0.95,
        duration: 1.6,
        ease: "sine.inOut",
      });
      const io = new IntersectionObserver((entries) =>
        entries[0].isIntersecting ? t.play() : t.pause(),
      );
      io.observe(card);
      cleanups.push(() => io.disconnect());
      ScrollTrigger.create({
        trigger: card,
        start: "top 92%",
        once: true,
        onEnter: () =>
          context.add(() =>
            gsap.from(card, {
              y: 50,
              rotation: i % 2 ? 4 : -4,
              duration: 0.9,
              ease: "power3.out",
              clearProps: "transform",
            }),
          ),
      });
    });
    const orbit = gsap.to(".connection-label", {
      rotation: 8,
      y: 4,
      duration: 2.4,
      stagger: 0.12,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
      paused: true,
    });
    const orbitIO = new IntersectionObserver((entries) =>
      entries[0].isIntersecting ? orbit.play() : orbit.pause(),
    );
    orbitIO.observe($(".connection"));
    cleanups.push(() => orbitIO.disconnect());
    $$(".folder-sheet").forEach((folder, i) => {
      const loop = gsap.to(folder, {
        y: i % 2 ? 8 : -8,
        duration: 2.2 + i * 0.12,
        yoyo: true,
        repeat: -1,
        ease: "sine.inOut",
        paused: true,
      });
      const io = new IntersectionObserver((entries) =>
        entries[0].isIntersecting ? loop.play() : loop.pause(),
      );
      io.observe(folder);
      cleanups.push(() => io.disconnect());
    });
    gsap.fromTo(
      ".folder-art",
      { y: 55, rotationY: -6, transformPerspective: 1000 },
      {
        y: -40,
        rotationY: 6,
        ease: "none",
        scrollTrigger: {
          trigger: ".folders-section",
          start: "top bottom",
          end: "bottom top",
          scrub: 0.85,
        },
      },
    );
    gsap.to(".hand-minute", {
      rotation: -210,
      ease: "none",
      scrollTrigger: {
        trigger: ".community-clock",
        start: "top bottom",
        end: "bottom top",
        scrub: 0.8,
      },
    });
    const title = $(".outro>h2");
    const titleHTML = title.innerHTML;
    title.innerHTML =
      '<span class="outro-line">Built in the open.</span><span class="outro-line">Shaped by us.</span>';
    cleanups.push(() => {
      title.innerHTML = titleHTML;
    });
    const finale = gsap.timeline({
      scrollTrigger: {
        trigger: ".outro",
        start: "top 85%",
        end: "top 10%",
        scrub: 0.8,
      },
    });
    finale.fromTo(
      ".outro-line:first-child",
      { y: -70, rotation: -6 },
      { y: 0, rotation: 0, ease: "power3.out", duration: 0.65 },
      0,
    );
    finale.fromTo(
      ".outro-line:last-child",
      { y: 100, rotation: 7 },
      { y: 0, rotation: 0, ease: "power3.out", duration: 0.65 },
      0.08,
    );
    if (window.SplitText) {
      const words = SplitText.create(".outro-line", {
        type: "words",
        aria: "none",
      });
      finale.from(
        words.words,
        {
          y: (i) => (i % 2 ? 60 : -45),
          rotation: (i) => (i % 2 ? 9 : -7),
          stagger: 0.045,
          duration: 0.8,
          ease: "power4.out",
        },
        0.05,
      );
      cleanups.push(() => words.revert());
    }
    finale.from(
      ".outro-card",
      {
        y: -110,
        rotationX: 8,
        transformPerspective: 1200,
        duration: 0.8,
        ease: "power3.out",
      },
      0.4,
    );
    finale.from(
      ".outro-card h3,.outro-card>.hand,.outro-card .pill-link,.outro footer",
      { y: -45, stagger: 0.09, duration: 0.65, ease: "power4.out" },
      0.5,
    );
    gsap.to(".outro-pixels>i", {
      y: (i) => (i % 2 ? 1 : -1) * 40,
      ease: "none",
      scrollTrigger: {
        trigger: ".outro",
        start: "top bottom",
        end: "bottom bottom",
        scrub: 0.8,
      },
    });
    // Re-enter the four navigation groups as the closing scene resolves.
    ScrollTrigger.create({
      trigger: ".outro",
      start: "top 30%",
      onEnter: () =>
        context.add(() => {
          gsap.fromTo(
            ".site-nav",
            { y: -95 },
            { y: 0, duration: 0.9, ease: "power4.out" },
          );
          gsap.fromTo(
            ".site-nav .wordmark,.site-nav nav,.site-nav>.pill-link>.pill-arrow,.site-nav>.pill-link>.pill-label",
            { y: -25, opacity: 0.1 },
            {
              y: 0,
              opacity: 1,
              duration: 0.75,
              stagger: 0.07,
              ease: "power4.out",
              clearProps: "transform,opacity",
            },
          );
        }),
    });
    setupDevelopers(cleanups);
    setupDoodles(cleanups, context);
  }

  function mount({ paused = false } = {}) {
    userPaused = paused;
    if (paused && noteTween) noteTween.progress(1);
    if (!window.gsap || !window.ScrollTrigger) return { revert() {} };
    gsap.registerPlugin(ScrollTrigger);
    if (window.MorphSVGPlugin) gsap.registerPlugin(MorphSVGPlugin);
    if (window.SplitText) gsap.registerPlugin(SplitText);
    const media = gsap.matchMedia();
    media.add(
      {
        motion: "(prefers-reduced-motion: no-preference)",
        desktop: "(min-width:1024px)",
      },
      (context) => {
        if (!context.conditions.motion || paused) return;
        const cleanups = [];
        const desktop = context.conditions.desktop;
        document.documentElement.classList.add("premium-motion");
        cleanups.push(() =>
          document.documentElement.classList.remove("premium-motion"),
        );
        if (window.Lenis && matchMedia("(pointer:fine)").matches) {
          const smooth = new Lenis({
            autoRaf: false,
            lerp: 0.075,
            smoothWheel: true,
            anchors: { offset: -95 },
          });
          const ticker = (time) => smooth.raf(time * 1000);
          smooth.on("scroll", ScrollTrigger.update);
          gsap.ticker.add(ticker);
          cleanups.push(() => {
            gsap.ticker.remove(ticker);
            smooth.destroy();
          });
        }
        cleanups.push(createFluidGrid());
        setupHero(cleanups, desktop, context);
        setupFeatureIcons(cleanups, context);
        setupHighlights(cleanups, desktop);
        setupRoadmap(cleanups, desktop);
        setupConnectedScenes(cleanups, desktop, context);
        const refresh = setTimeout(() => ScrollTrigger.refresh(), 400);
        cleanups.push(() => clearTimeout(refresh));
        return () => cleanups.reverse().forEach((clean) => clean());
      },
    );
    return media;
  }

  function swapNote(direction, commit) {
    if (noteBusy) return;
    if (!window.gsap) {
      commit();
      return;
    }
    noteBusy = true;
    const content = $(".creator-note-copy");
    const from = content.getBoundingClientRect().height;
    content.style.minHeight = from + "px";
    noteTween = gsap.timeline({
      onComplete: () => {
        noteBusy = false;
        content.style.minHeight = "";
        gsap.set(content, { clearProps: "transform,opacity" });
      },
    });
    noteTween.to(content, {
      x: -direction * 42,
      opacity: 0,
      duration: 0.25,
      ease: "power2.in",
      onComplete: commit,
    });
    noteTween.fromTo(
      content,
      { x: direction * 48, opacity: 0 },
      { x: 0, opacity: 1, duration: 0.65, ease: "power4.out" },
    );
  }

  // Keep native details semantics while animating both opening and closing.
  $$(".faq-list details").forEach((details) => {
    const summary = details.querySelector("summary");
    let animation;
    let intendedOpen = details.open;
    summary.addEventListener("click", (event) => {
      if (reduced.matches || userPaused) return;
      event.preventDefault();
      const start = details.getBoundingClientRect().height;
      if (animation) {
        animation.cancel();
        animation = null;
      }
      const opening = !intendedOpen;
      intendedOpen = opening;
      const closed = summary.getBoundingClientRect().height;
      if (opening) details.open = true;
      const end = opening ? details.getBoundingClientRect().height : closed;
      details.style.overflow = "hidden";
      animation = details.animate(
        [{ height: start + "px" }, { height: end + "px" }],
        {
          duration: opening ? 500 : 350,
          easing: "cubic-bezier(.22,1,.36,1)",
          fill: "both",
        },
      );
      const icon = summary.querySelector("span");
      if (icon)
        icon.animate(
          [
            { transform: opening ? "rotate(0deg)" : "rotate(45deg)" },
            { transform: opening ? "rotate(45deg)" : "rotate(0deg)" },
          ],
          {
            duration: opening ? 450 : 300,
            easing: "cubic-bezier(.22,1,.36,1)",
          },
        );
      animation.onfinish = () => {
        details.open = opening;
        animation.cancel();
        animation = null;
        details.style.overflow = "";
        if (window.ScrollTrigger) ScrollTrigger.refresh();
      };
    });
    reduced.addEventListener("change", () => {
      if (animation) {
        animation.finish();
      }
    });
  });
  reduced.addEventListener("change", () => {
    if (reduced.matches && noteTween) noteTween.progress(1);
  });
  window.AlamMotion = { mount, swapNote, isNoteBusy: () => noteBusy };
})();
