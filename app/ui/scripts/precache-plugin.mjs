import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, join, posix, relative, resolve } from 'node:path';
import process from 'node:process';

const PRECACHE_EXTENSIONS = new Set([
  '.html',
  '.js',
  '.mjs',
  '.css',
  '.wasm',
  '.uaipack',
  '.woff2',
  '.svg',
  '.png',
  '.json',
]);

const PRECACHE_EXCLUDED_FILES = new Set(['sw.js', 'precache-manifest.json']);

function collectPrecacheFiles(rootDir, currentDir = rootDir) {
  const entries = readdirSync(currentDir, { withFileTypes: true }).sort((a, b) =>
    a.name < b.name ? -1 : a.name > b.name ? 1 : 0,
  );
  const collected = [];

  for (const entry of entries) {
    const absPath = join(currentDir, entry.name);
    if (entry.isDirectory()) {
      collected.push(...collectPrecacheFiles(rootDir, absPath));
      continue;
    }
    if (!entry.isFile()) {
      continue;
    }
    const relPosix = relative(rootDir, absPath).split('\\').join(posix.sep);
    if (PRECACHE_EXCLUDED_FILES.has(relPosix)) {
      continue;
    }
    const ext = extname(entry.name).toLowerCase();
    if (!PRECACHE_EXTENSIONS.has(ext)) {
      continue;
    }
    collected.push(`./${relPosix}`);
  }

  return collected;
}

function readPackageVersion(rootDir) {
  const envVersion = process.env.UAIFOOT_VERSION?.trim();
  if (envVersion) {
    return envVersion;
  }
  const pkgPath = resolve(rootDir, 'package.json');
  if (!existsSync(pkgPath)) {
    return '0.1.0';
  }
  const parsed = JSON.parse(readFileSync(pkgPath, 'utf-8'));
  return typeof parsed.version === 'string' && parsed.version.length > 0 ? parsed.version : '0.1.0';
}

export function uaifootPrecacheManifestPlugin() {
  let resolvedConfig;

  return {
    name: 'uaifoot-precache-manifest',
    apply: 'build',
    configResolved(config) {
      resolvedConfig = config;
    },
    closeBundle() {
      const rootDir = resolvedConfig?.root ?? process.cwd();
      const outDir = resolve(rootDir, resolvedConfig?.build?.outDir ?? 'dist');
      if (!existsSync(outDir)) {
        return;
      }

      const fileAssets = collectPrecacheFiles(outDir).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
      const assets = ['./', ...fileAssets];
      const version = readPackageVersion(rootDir);

      const hasher = createHash('sha256');
      hasher.update(`version:${version}\n`);
      for (const relAsset of fileAssets) {
        const absPath = resolve(outDir, relAsset.slice(2));
        hasher.update(`file:${relAsset}\n`);
        hasher.update(readFileSync(absPath));
        hasher.update('\n');
      }
      const revision = hasher.digest('hex').slice(0, 12);

      const manifest = {
        version,
        revision,
        assets,
      };
      writeFileSync(
        resolve(outDir, 'precache-manifest.json'),
        `${JSON.stringify(manifest, null, 2)}\n`,
        'utf-8',
      );

      const swPath = resolve(outDir, 'sw.js');
      if (!existsSync(swPath)) {
        throw new Error(`Service Worker ausente no build: ${swPath}`);
      }
      const rawSwSource = readFileSync(swPath, 'utf-8');
      if (
        !rawSwSource.includes('__UAIFOOT_SW_VERSION__') ||
        !rawSwSource.includes('__UAIFOOT_SW_REVISION__')
      ) {
        throw new Error(
          `Placeholders __UAIFOOT_SW_VERSION__ ou __UAIFOOT_SW_REVISION__ ausentes em ${swPath}`,
        );
      }
      const swSource = rawSwSource
        .replace(/__UAIFOOT_SW_VERSION__/g, () => version)
        .replace(/__UAIFOOT_SW_REVISION__/g, () => revision);
      writeFileSync(swPath, swSource, 'utf-8');
    },
  };
}
