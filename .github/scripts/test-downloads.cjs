const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { test } = require('node:test');
const vm = require('node:vm');

const source = readFileSync('docs/assets/js/alam-story.js', 'utf8');
const start = source.indexOf('  const downloadSection =');
const end = source.indexOf('  configureMotion();', start);
assert.ok(start >= 0 && end > start, 'Download controller must be present');
const controller = source.slice(start, end);
const base = 'https://github.com/Omnicode786/alam-ki-chats/releases/';

function element(extra = {}) {
  return {
    attributes: {}, listeners: {}, textContent: '',
    setAttribute(name, value) { this.attributes[name] = value; },
    addEventListener(name, callback) { this.listeners[name] = callback; },
    ...extra,
  };
}

async function page(response) {
  const label = element();
  const link = element({ querySelector: () => label });
  const status = element();
  const version = element();
  const notes = element();
  const portable = element();
  const buttons = ['installer', 'portable'].map(format => element({ dataset: { format } }));
  const elements = {
    '#download': element({ dataset: { version: '0.0.01', releaseTag: 'v0.0.01',
      installerSize: '31233227', portableSize: '39110853' } }),
    '.release-link': link, '.release-status': status,
    '.release-notes-link': notes, '.portable-download-link': portable,
  };
  vm.runInNewContext(controller, {
    $: selector => elements[selector],
    $$: selector => selector === '[data-format]' ? buttons : [version],
    AbortController, setTimeout, clearTimeout,
    fetch: async () => {
      if (response instanceof Error) throw response;
      return { ok: true, json: async () => response };
    },
  });
  await new Promise(resolve => setImmediate(resolve));
  return { label, link, status, version, notes, portable, buttons };
}

function release(tag = 'v0.0.02') {
  return {
    tag_name: tag, html_url: base + 'tag/' + tag, draft: false, prerelease: false,
    assets: ['AlamTalk-Setup-x64.exe', 'AlamTalk-Portable-x64.zip', 'checksums.txt', 'checksums.txt.sig']
      .map(name => ({ name, size: 2097152, browser_download_url: base + 'download/' + tag + '/' + name })),
  };
}

test('published installer stays available when the API is unavailable', async () => {
  const ui = await page(new Error('offline'));
  assert.equal(ui.link.href, base + 'download/v0.0.01/AlamTalk-Setup-x64.exe');
  assert.equal(ui.label.textContent, 'Download 0.0.01');
  assert.match(ui.status.textContent, /29\.8 MiB/);
  assert.equal(ui.version.textContent, '0.0.01');
});

test('portable selection changes the package, size and accessible state', async () => {
  const ui = await page(new Error('rate limited'));
  ui.buttons[1].listeners.click();
  assert.equal(ui.link.href, base + 'download/v0.0.01/AlamTalk-Portable-x64.zip');
  assert.match(ui.status.textContent, /37\.3 MiB.*Unzip/);
  assert.equal(ui.buttons[1].attributes['aria-pressed'], 'true');
  assert.equal(ui.buttons[0].attributes['aria-pressed'], 'false');
  assert.match(ui.link.attributes['aria-label'], /0\.0\.01.*portable/);
});

test('a complete newer release updates the version, links and sizes', async () => {
  const ui = await page(release());
  assert.equal(ui.version.textContent, '0.0.02');
  assert.equal(ui.link.href, base + 'download/v0.0.02/AlamTalk-Setup-x64.exe');
  assert.match(ui.status.textContent, /2\.0 MiB/);
  assert.equal(ui.notes.href, base + 'tag/v0.0.02');
  assert.equal(ui.portable.href, base + 'download/v0.0.02/AlamTalk-Portable-x64.zip');
});

for (const kind of ['draft', 'prerelease', 'missing signature', 'foreign URL']) {
  test(`does not replace the published download with a ${kind}`, async () => {
    const data = release();
    if (kind === 'draft' || kind === 'prerelease') data[kind] = true;
    if (kind === 'missing signature') data.assets.pop();
    if (kind === 'foreign URL') data.assets[0].browser_download_url = 'https://example.com/setup.exe';
    const ui = await page(data);
    assert.equal(ui.version.textContent, '0.0.01');
    assert.equal(ui.link.href, base + 'download/v0.0.01/AlamTalk-Setup-x64.exe');
  });
}
