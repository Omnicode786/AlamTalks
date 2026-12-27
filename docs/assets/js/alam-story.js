(() => {
  'use strict';
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const chapters = document.querySelectorAll('.feature-chapter');
  if ('IntersectionObserver' in window) {
    const observer = new IntersectionObserver(entries => {
      for (const entry of entries) if (entry.isIntersecting) {
        document.querySelectorAll('[data-chapter]').forEach(link => {
          if (link.dataset.chapter === entry.target.id) link.setAttribute('aria-current', 'true');
          else link.removeAttribute('aria-current');
        });
      }
    }, { rootMargin: '-15% 0px -45% 0px', threshold: 0 });
    chapters.forEach(chapter => observer.observe(chapter));
  }
  const stage = document.querySelector('.hero-stage');
  const frame = document.querySelector('.app-frame');
  const notes = [...document.querySelectorAll('.float-note')];
  let frameRequest = 0;
  let visible = true;
  function draw() {
    frameRequest = 0;
    if (reduced.matches || !visible || document.hidden) return;
    const bounds = stage.getBoundingClientRect();
    const progress = Math.max(0, Math.min(1, -bounds.top / Math.max(1, bounds.height)));
    frame.style.transform = 'translate3d(0,' + (-progress * 45) + 'px,0) scale(' + (1 + progress * .035) + ')';
    notes.forEach((note, i) => { note.style.transform = 'translate3d(0,' + (progress * (i ? -75 : -30)) + 'px,0)'; });
  }
  function requestDraw() { if (!frameRequest && !reduced.matches && visible) frameRequest = requestAnimationFrame(draw); }
  if ('IntersectionObserver' in window) new IntersectionObserver(entries => {
    visible = entries[0].isIntersecting;
    if (visible) requestDraw();
  }).observe(stage);
  window.addEventListener('scroll', requestDraw, { passive: true });
  window.addEventListener('resize', requestDraw, { passive: true });
  reduced.addEventListener('change', () => {
    frame.getAnimations().forEach(animation => animation.cancel());
    frame.style.transform = '';
    notes.forEach(note => { note.style.transform = ''; });
    requestDraw();
  });
  document.addEventListener('visibilitychange', requestDraw);
  requestDraw();
  // Content stays visible; a short positional settle marks each new chapter.
  if ('IntersectionObserver' in window) {
    const settle = new IntersectionObserver(entries => {
      entries.forEach(entry => {
        if (!entry.isIntersecting) return;
        if (!reduced.matches && entry.target.animate) entry.target.animate(
          [{ transform: 'translateY(18px)' }, { transform: 'translateY(0)' }],
          { duration: 800, easing: 'cubic-bezier(.22,1,.36,1)' }
        );
        settle.unobserve(entry.target);
      });
    }, { threshold: .12 });
    document.querySelectorAll('.manifesto-copy, .feature-chapter, .community h2, .creator h2').forEach(el => settle.observe(el));
  }
  document.querySelectorAll('.feature-guide details').forEach(details => {
    details.addEventListener('toggle', () => {
      if (details.open && !reduced.matches) details.querySelector('div').animate(
        [{ transform: 'translateY(-6px)' }, { transform: 'translateY(0)' }],
        { duration: 300, easing: 'cubic-bezier(.22,1,.36,1)' }
      );
    });
  });
  if (!reduced.matches && frame.animate) {
    frame.animate([{ transform: 'translateY(24px)' }, { transform: 'translateY(0)' }],
      { duration: 1000, easing: 'cubic-bezier(.22,1,.36,1)' });
  }
  // Resolve actual assets, never assume a release or an installer exists.
  const abort = new AbortController();
  const timeout = setTimeout(() => abort.abort(), 5000);
  fetch('https://api.github.com/repos/Omnicode786/alam-ki-chats/releases/latest', {
    signal: abort.signal, headers: { Accept: 'application/vnd.github+json' }
  }).then(response => {
    if (!response.ok) throw new Error('No published release');
    return response.json();
  }).then(release => {
    const installer = release.assets?.find(asset => asset.name === 'AlamTalk-Setup-x64.exe');
    if (!installer || !installer.browser_download_url.startsWith('https://github.com/Omnicode786/alam-ki-chats/releases/download/')) return;
    const link = document.querySelector('[data-download]');
    link.href = installer.browser_download_url;
    link.replaceChildren(document.createTextNode('Download installer '));
    const icon = document.createElement('span'); icon.setAttribute('aria-hidden', 'true'); icon.textContent = '↓'; link.append(icon);
    document.querySelector('.release-status').textContent = 'Latest release: ' + release.tag_name + '. Portable builds and release notes are available on GitHub.';
  }).catch(() => { /* Static release and Actions links remain usable. */ })
    .finally(() => clearTimeout(timeout));
})();
