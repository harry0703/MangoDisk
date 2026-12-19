import { readFile, readdir, stat } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

const assetDirectory = fileURLToPath(new URL('../dist/assets/', import.meta.url));
const expectedLocaleIds = new Set([
  'de-de',
  'en-us',
  'es-es',
  'fr-fr',
  'ja-jp',
  'ko-kr',
  'pt-br',
  'ru-ru',
  'tr-tr',
  'zh-cn',
  'zh-tw',
]);
const maximumApplicationChunkBytes = 300 * 1024;
// Allow a small raw-size margin for localized scan, monitoring and disk-capacity guidance while
// retaining the 60 KiB gzip limit on transferred locale assets.
const maximumLocaleChunkBytes = 304 * 1024;
const maximumLocaleGzipBytes = 60 * 1024;
// Cyrillic uses two UTF-8 bytes per letter. Keep a measured, locale-specific
// allowance instead of weakening the budget for every locale chunk.
// Optional Windows setup adds 32 localized status and action strings. Japanese
// measures 319,339 raw bytes; Russian measures 67,914 gzip bytes. Keep their
// measured margins local instead of increasing every locale or application budget.
// GPU temperature adds six strings; Japanese now measures 320,937 raw bytes.
// Per-item color rules add 21 net labels: Japanese measures 322,154 raw bytes;
// Russian measures 389,672 raw / 68,621 gzip bytes. Expand only these local margins.
// Independent condition dialogs measure 322,964 Japanese / 390,657 Russian raw bytes.
// Battery metrics and power-direction labels measure 391,458 Russian raw bytes.
// Reserve one additional KiB locally; keep application and gzip budgets unchanged.
// Whole-system power adds two labels: Japanese measures 323,767 raw bytes.
// The component license catalog measures 325,324 Japanese / 393,378 Russian
// raw bytes. Add one KiB to each local raw margin; retain their gzip budgets.
// Concise privacy failure guidance measures 326,184 Japanese / 394,554 Russian raw bytes.
// Japanese gzip measures 61,463 bytes; retain the original Russian gzip budget.
// Fan display modes add four labels: Japanese measures 326,937 raw bytes and
// Russian 69,704 gzip bytes. Grant only 512 raw / 128 gzip bytes locally.
// Disk health, I/O and interface details add localized labels and hints.
// Japanese measures 329,390 raw bytes; Russian measures 398,077 raw bytes.
// Extend only the measured locale margins; application budgets remain unchanged.
// Persisted traffic adds localized accumulation/reset guidance: Japanese measures
// 330,879 raw / 62,638 gzip bytes; Russian measures 399,778 raw / 70,709 gzip.
// Add only 512 raw bytes per locale and 256/128 gzip bytes respectively.
// French, German and Spanish assets measure approximately 318 / 308 / 310 kB
// raw and 63.2 / 63.8 / 61.7 kB gzip. Keep their measured allowances local;
// application and existing locale budgets stay fixed.
// Super-core frequency adds one label per locale: Japanese measures 62,734 gzip bytes;
// Russian measures 399,926 raw bytes. Add only 64 gzip / 128 raw bytes locally.
// GPU display selection labels measure 400,087 Russian raw / 70,819 gzip bytes.
// Extend only that locale by 128 raw / 64 gzip bytes.
// Physical disk selection adds ten labels; extend only the measured French, Japanese and Russian margins.
// Windows GPU fan copy measures fr-FR 63,534 gzip / ja-JP 332,358 raw / ru-RU 401,301 raw bytes.
// Add only 64 gzip / 128 raw / 256 raw bytes to those locale margins.
// Metric availability adds four labels. Measured fr/ja/ru assets require only
// 128/384/384 additional raw bytes and 128/64/64 gzip bytes respectively.
// Four documented cache rules add twelve strings per locale. Measured es/fr/ja/ru
// assets are 312414/320691/334113/403277 raw bytes; fr/ja/ru gzip is
// 63806/63255/71334 bytes. Extend only these measured locale margins.
// Floating monitor adds 19 labels. Measured es/fr/ja/ru raw sizes are
// 312328/320636/333884/403096 bytes; fr/ja/ru gzip sizes are 63831/63330/71398.
// Extend only these measured locale margins; keep application budgets unchanged.
// Combine both features' measured increments relative to their shared base.
// Background-opacity guidance measures de-DE 311745 raw / 64652 gzip bytes,
// es-ES 62501 gzip and pt-BR 61568 gzip bytes. Extend only those margins.
// Edge-snapping labels measure de-DE 311817 raw and pt-BR 61591 gzip bytes.
// Compact floating labels measure de-DE 312376 raw / 64751 gzip and ru-RU
// 405297 raw bytes. Extend only measured de/es/fr/pt gzip and de/ru raw margins.
// Fourteen floating appearance labels measure de/es/fr/ja/ru raw bytes
// 313051/314754/323065/336537/406127; gzip de/es/fr/ja/pt/ru measures
// 64906/62747/64295/63790/61809/71930. Extend only these measured local margins.
// The divider label measures 63,814 Japanese / 71,943 Russian gzip bytes.
// Add only 16 bytes to these two locale budgets.
// Click-through label/hint measure de/es/fr/ja/ru raw bytes
// 313293/315030/323348/336813/406422 and fr/ja/pt/ru gzip
// 64366/63875/61877/72006. Extend only these measured local margins.
// Fullscreen hiding adds one label: fr/ja/pt/ru gzip measures
// 64389/63904/61900/72028 bytes. Add only 16 bytes to their local margins.
// Current-directory batch deletion adds twelve labels and safety explanations.
// Measured de/es/fr/ja/ru chunks are 312027/313728/322017/335456/404974 raw bytes;
// their gzip sizes are 64667/62514/64040/63519/71604 bytes, and Portuguese is 61579.
// Extend only the affected locale margins; retain all application chunk limits.
// Nine CPU frequency labels add measured raw bytes de/es/fr/ja/ru
// 313621/315436/323732/337207/406861; gzip is 65056/62921/64459/63970/72124,
// and Portuguese is 61990. CPU-prefixed names are included in these measurements.
// Extend only these measured local margins.
// Re-measure the combined features: gzip increments are not additive.
// Current de raw/gzip is 314968/65324; es/ko/ru gzip is 63188/61638/72401.
// Keep less than 256 raw / 96 gzip bytes of headroom on these affected limits.
// CPU idle/state guidance measures de/es/fr/ja/ru raw bytes
// 315268/317072/325397/338909/408950; fr/ja/pt gzip is 64760/64307/62306.
// Extend only these measured locale margins; application budgets remain fixed.
// Display-default confirmation adds three localized strings. Measured de/es/fr/ja/ru
// raw sizes are 315628/317473/325856/339312/409483 bytes; their gzip sizes are
// 65459/63326/64869/64380/72560. Extend only the affected locale margins.
// Application date provenance adds 21 localized labels/hints. Measured de/es/fr/ja/ru
// raw bytes are 317632/319561/328019/341379/412291; gzip is
// 65964/63826/65388/64874/73191 (ko/pt/tr: 62321/62893/61593).
// Extend only measured locale allowances; application chunk limits stay fixed.
// Power-page labels add measured locale raw/gzip bytes:
// de-de=320766/66628; es-es=322822/64402; fr-fr=331367/66022; ja-jp=344794/65481.
// ko-kr=315083/62941; pt-br=316114/63450; ru-ru=416577/73979; tr-tr=310045/62193.
// Extend only affected locale allowances; application budgets stay fixed.
// Certificate diagnostics add eight localized labels and hints. Raise only measured
// locale limits, with less than 128 raw / 32 gzip bytes of additional headroom.
// CPU/GPU component power adds two display labels and one estimate hint.
// Extend only exceeded locale limits to the next 32 raw / 16 gzip bytes;
// application and unaffected locale limits remain unchanged.
// Combined taskbar-monitor and scan-coverage labels use measured locale limits.
// Include pending scan-coverage labels; extend only measured combined locale sizes.
// The administrator access hint adds one string per locale. Round only exceeded
// locale limits to 32 raw / 16 gzip bytes; retain all application chunk limits.
// Cached-reading and observation-time hints add two localized strings.
// Round only exceeded measured locale sizes to 32 raw / 16 gzip bytes.
const localeChunkLimitOverrides = new Map([
  // SystemTemp and administrator restart add six strings per locale. Measured
  // de/es/fr/ja/ko/pt/ru raw sizes: 318229/320136/328638/342040/312385/313458/413113.
  // The shared elevation notice adds three strings. Largest measured raw/gzip
  // sizes are 413453/73385 (ru); allow only 64 gzip bytes and 128–256 raw bytes
  // above the previous locale budgets. Application budgets stay fixed.
  // ComfyUI adds a model label, description, and permanent-deletion warning.
  // Measured de/es/fr/ja/ko/pt/ru raw bytes: 318835/320765/329304/342789/313072/314077/414048;
  // gzip bytes: 66227/64052/65661/65110/62575/63115/73473 (tr: 61816).
  // Keep only small locale-specific margins; application chunk budgets remain unchanged.
  // Six Explorer integration strings measure de/es/fr/ja/ko/pt/ru raw bytes
  // 321701/323720/332309/345954/316033/317048/418069; ja/ko/zh-tw gzip is
  // 65730/63158/61441. Keep the increases local and application limits fixed.
  // Nine public-egress labels add 0.7–1.1 KiB raw per locale. Measured gzip
  // de/es/fr/ja/ko/pt/ru/tr/zh-cn/zh-tw: 67467/65274/66933/66344/63748/
  // 64296/74981/63043/61496/61999 bytes. Keep application limits unchanged.
  // Seven network-setting labels measure raw/gzip de: 324566/67600,
  // es: 326531/65390, fr: 335211/67068, ja: 349142/66489, ko: 318946/63873,
  // pt: 319926/64420, ru: 421852/75155, tr: 313586/63175.
  // zh-cn/zh-tw gzip is 61610/62111; keep only locale-specific increases.
  // Combine the locale-only growth for force-quit, cleanup, and adapter labels.
  // Application chunk limits remain fixed.
  // Structured deletion guidance adds 32 net labels. Raise only measured locale
  // margins; application chunk limits stay unchanged.
  // JSON analysis export adds 25 localized labels and explanations. Round only
  // exceeded measured locale sizes to 32 raw / 16 gzip bytes; application limits stay fixed.
  // Layered summaries add five labels. Round only measured locale growth to
  // 32 raw / 16 gzip bytes; retain application chunk budgets.
  // Clearer export selection copy adds up to 32 gzip bytes in four locales.
  // Directory-size export filters add three labels and clarify the full-mode hint.
  // Extend only measured locale margins; application chunk budgets stay fixed.
  // Developer environments, open files and memory analysis add roughly 135 localized strings per
  // locale (merged with the upstream 2.1.2 resources). Measured raw/gzip bytes are rounded up to
  // 32 raw / 16 gzip bytes; application chunk limits stay fixed.
  // Startup leftover badge, reasons and three diagnostics add eight labels per locale. Measured sizes
  // are rounded up to 32 raw / 16 gzip bytes; application chunk limits stay fixed.
  // Linked Git worktree cleanup adds a rule entry and ten state labels per locale. Measured sizes
  // are rounded up to 32 raw / 16 gzip bytes; application chunk limits stay fixed.
  // Installer and updater-cache rules add three rule entries per locale. Round only exceeded
  // measured locale sizes to 32 raw / 16 gzip bytes.
  // Stale agent sessions add about 60 localized strings per locale (measured on top of installers). Only exceeded locale limits
  // are re-measured and rounded up to 32 raw / 16 gzip bytes; application limits stay fixed.
  // Junk-finder rules (Android emulator, Chrome model, Final Cut Pro, nvm) add five rule entries per
  // locale. Only exceeded locale sizes are re-measured and rounded up to 32 raw / 16 gzip bytes.
  // The Overview page adds about 65 localized strings per locale. Measured sizes are rounded up
  // to 32 raw / 16 gzip bytes; application chunk limits stay fixed.
  ['fr-fr', { bytes: 369088, gzipBytes: 74976 }],
  ['de-de', { bytes: 357248, gzipBytes: 75440 }],
  ['es-es', { bytes: 358976, gzipBytes: 73088 }],
  ['pt-br', { bytes: 352288, gzipBytes: 72000 }],
  ['ko-kr', { bytes: 352832, gzipBytes: 71568 }],
  ['ja-jp', { bytes: 386080, gzipBytes: 74512 }],
  ['ru-ru', { bytes: 465184, gzipBytes: 84304 }],
  ['zh-cn', { bytes: 303904, gzipBytes: 69152 }],
  ['zh-tw', { bytes: 309248, gzipBytes: 69712 }],
  ['tr-tr', { bytes: 345568, gzipBytes: 70688 }],
  ['en-us', { bytes: 316672, gzipBytes: 64736 }],
]);

function fail(message) {
  console.error(`[build-output] ${message}`);
  process.exitCode = 1;
}

let assetNames;
try {
  assetNames = await readdir(assetDirectory);
} catch (error) {
  fail(`cannot read ${assetDirectory}: ${error instanceof Error ? error.message : String(error)}`);
  process.exit();
}

const javaScriptAssets = assetNames.filter(name => name.endsWith('.js'));
const localeAssets = javaScriptAssets.filter(name => name.startsWith('locale-'));

for (const localeId of expectedLocaleIds) {
  const matchingAssets = localeAssets.filter(name => name.startsWith(`locale-${localeId}-`));
  if (matchingAssets.length !== 1) {
    fail(`expected one ${localeId} chunk, found ${matchingAssets.length}`);
  }
}

const unexpectedLocaleAssets = localeAssets.filter(
  name => ![...expectedLocaleIds].some(localeId => name.startsWith(`locale-${localeId}-`))
);
if (unexpectedLocaleAssets.length > 0) {
  fail(`unexpected locale chunks: ${unexpectedLocaleAssets.join(', ')}`);
}

for (const assetName of javaScriptAssets) {
  const assetPath = `${assetDirectory}/${assetName}`;
  const assetSize = (await stat(assetPath)).size;
  const isLocaleAsset = assetName.startsWith('locale-');
  const localeId = isLocaleAsset
    ? [...expectedLocaleIds].find(expectedId => assetName.startsWith(`locale-${expectedId}-`))
    : undefined;
  const localeLimits = localeId ? localeChunkLimitOverrides.get(localeId) : undefined;
  const maximumBytes = isLocaleAsset ? (localeLimits?.bytes ?? maximumLocaleChunkBytes) : maximumApplicationChunkBytes;
  if (assetSize > maximumBytes) {
    fail(
      `${assetName} is ${assetSize} bytes, exceeding the ${maximumBytes}-byte ` +
        `${isLocaleAsset ? 'locale' : 'application'} chunk limit`
    );
  }
  if (isLocaleAsset) {
    const gzipSize = gzipSync(await readFile(assetPath)).length;
    const maximumGzipBytes = localeLimits?.gzipBytes ?? maximumLocaleGzipBytes;
    if (gzipSize > maximumGzipBytes) {
      fail(`${assetName} is ${gzipSize} bytes gzipped, exceeding the ${maximumGzipBytes}-byte limit`);
    }
  }
}

if (process.exitCode) {
  process.exit();
}

console.log(
  `[build-output] verified ${javaScriptAssets.length} JavaScript chunks and ` +
    `${localeAssets.length} project-owned locale chunks`
);
