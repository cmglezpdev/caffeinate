import { endpoint, parseRelease, type AssetKind, type Release } from '../data/release';

function apply(release: Release) {
  document.querySelectorAll<HTMLElement>('[data-release-version]').forEach((element) => {
    element.textContent = release.version;
    element.hidden = false;
  });
  document.querySelectorAll<HTMLAnchorElement>('a[data-asset]').forEach((link) => {
    link.href = release.assets[link.dataset.asset as AssetKind];
    link.setAttribute('aria-label', `Download Caffeinate ${release.version} for ${link.dataset.platformLabel}, ${link.dataset.downloadLabel}`);
  });
}

fetch(endpoint, { headers: { Accept: 'application/vnd.github+json' } })
  .then((response) => (response.ok ? response.json() : Promise.reject(new Error(`HTTP ${response.status}`))))
  .then((data: unknown) => apply(parseRelease(data)))
  .catch(() => {});
