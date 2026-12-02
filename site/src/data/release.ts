export type AssetKind = 'dmg-arm64' | 'dmg-x64' | 'msi' | 'deb' | 'appimage';
export type Release = {
  version: string;
  assets: Record<AssetKind, string>;
};

export const endpoint = 'https://api.github.com/repos/cmglezpdev/caffeinate/releases/latest';
export const latestReleaseUrl = 'https://github.com/cmglezpdev/caffeinate/releases/latest';
const assetPatterns: Record<AssetKind, RegExp> = {
  'dmg-arm64': /^Caffeinate_.+_aarch64\.dmg$/,
  'dmg-x64': /^Caffeinate_.+_x64\.dmg$/,
  msi: /^Caffeinate_.+_x64_en-US\.msi$/,
  deb: /^Caffeinate_.+_amd64\.deb$/,
  appimage: /^Caffeinate_.+_amd64\.AppImage$/,
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function releaseUrl(value: unknown, prefix: string): string {
  if (typeof value !== 'string' || !value.startsWith(prefix)) {
    throw new Error(`Invalid Caffeinate release URL: expected ${prefix}`);
  }
  return value;
}

export function parseRelease(data: unknown): Release {
  if (!isRecord(data) || typeof data.tag_name !== 'string' || !/^v?\d+\.\d+\.\d+/.test(data.tag_name) || !Array.isArray(data.assets)) {
    throw new Error('Invalid Caffeinate release response: expected a version and assets array.');
  }
  const assets: unknown[] = data.assets;
  const findAsset = (kind: AssetKind): string => {
    const matches = assets.filter((asset: unknown) => isRecord(asset) && typeof asset.name === 'string' && assetPatterns[kind].test(asset.name));
    const asset: unknown = matches[0];
    if (matches.length !== 1 || !isRecord(asset)) {
      throw new Error(`Caffeinate release ${data.tag_name} must have exactly one ${kind} asset; found ${matches.length}.`);
    }
    return releaseUrl(asset.browser_download_url, 'https://github.com/cmglezpdev/caffeinate/releases/download/');
  };
  return {
    version: data.tag_name.startsWith('v') ? data.tag_name : `v${data.tag_name}`,
    assets: {
      'dmg-arm64': findAsset('dmg-arm64'),
      'dmg-x64': findAsset('dmg-x64'),
      msi: findAsset('msi'),
      deb: findAsset('deb'),
      appimage: findAsset('appimage'),
    },
  };
}
