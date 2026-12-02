import type { AssetKind } from './release';

export type Os = 'mac' | 'windows' | 'linux';
export const operatingSystems: Os[] = ['mac', 'windows', 'linux'];
export type Platform = {
  label: string;
  arch: string;
  command: { prompt: '$' | 'PS>'; text: string };
  note: string;
  fileNote: string;
  downloads: { label: string; asset: AssetKind }[];
  typed: string;
  tray: string;
};
const curl = 'curl -fsSL https://raw.githubusercontent.com/cmglezpdev/caffeinate/main/install.sh | sh';
export const platforms: Record<Os, Platform> = {
  mac: {
    label: 'macOS', arch: 'Apple silicon + Intel', command: { prompt: '$', text: curl },
    note: 'Paste it in Terminal. It copies Caffeinate to Applications.',
    fileNote: 'The app is not notarized, so macOS blocks a DMG downloaded in the browser until you click Open Anyway in System Settings › Privacy & Security. The command skips that.',
    downloads: [{ label: 'Apple silicon .dmg', asset: 'dmg-arm64' }, { label: 'Intel .dmg', asset: 'dmg-x64' }],
    typed: 'curl -fsSL …/install.sh | sh', tray: 'menu bar',
  },
  windows: {
    label: 'Windows', arch: 'x64',
    command: { prompt: 'PS>', text: 'irm https://raw.githubusercontent.com/cmglezpdev/caffeinate/main/install.ps1 | iex' },
    note: 'Paste it in PowerShell.',
    fileNote: 'SmartScreen may stop the installer: click More info › Run anyway.',
    downloads: [{ label: '.msi', asset: 'msi' }],
    typed: 'irm …/install.ps1 | iex', tray: 'tray',
  },
  linux: {
    label: 'Linux', arch: 'x86_64', command: { prompt: '$', text: curl },
    note: 'On apt systems it installs the .deb, which includes caff. Otherwise it puts the AppImage in ~/.local/bin.',
    fileNote: '',
    downloads: [{ label: '.deb', asset: 'deb' }, { label: '.AppImage', asset: 'appimage' }],
    typed: 'curl -fsSL …/install.sh | sh', tray: 'tray',
  },
};
export function isOs(value: string | undefined): value is Os {
  return value === 'mac' || value === 'windows' || value === 'linux';
}
