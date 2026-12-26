/**
 * Rejects locale fields that have no production-code consumer. Literal keys
 * are discovered from frontend source, while typed runtime keys are listed
 * explicitly so a removed enum value cannot leave translation work behind.
 */
import { readFileSync, readdirSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { duplicateJsonKeys } from './duplicate-json-keys.mjs';

const projectRoot = resolve(import.meta.dirname, '..');
const sourceRoot = join(projectRoot, 'src');
const coreRoot = join(projectRoot, 'src-tauri', 'crates', 'mangodisk-core');
const localePaths = [
  'src/locales/zh-CN.json',
  'src/locales/zh-TW.json',
  'src/locales/en-US.json',
  'src/locales/ja-JP.json',
  'src/locales/ko-KR.json',
  'src/locales/ru-RU.json',
  'src/locales/tr-TR.json',
  'src/locales/pt-BR.json',
  'src/locales/fr-FR.json',
  'src/locales/de-DE.json',
  'src/locales/es-ES.json',
];
const sourceExtensions = new Set(['.ts', '.vue']);

const commandErrorCodes = [
  'operationBusy',
  'invalidInput',
  'operationCancelled',
  'operationFailed',
  'permissionDenied',
  'persistenceFailed',
  'taskJoinFailed',
];
const dynamicKeyGroups = {
  'fileDeletion.reasons': ['accessDenied', 'resourceBusy', 'itemChanged', 'protected', 'notFound', 'other'],
  'fileDeletion.hints': ['itemChanged', 'protected', 'other'],
  fileDeletion: ['copied', 'failed'],
  // Native floating menus and typed platform display-mode selectors.
  floatingMonitor: ['menuBar', 'taskbar', 'tray', 'floating', 'both', 'resetPosition'],
  'floatingMonitor.fontSizes': ['standard', 'larger', 'large', 'extraLarge'],
  'floatingMonitor.backgrounds': ['default', 'darkGray', 'inkBlue', 'warmWhite', 'lightGray', 'black', 'white'],
  // Native startup and recovery dialogs remain usable when Vue cannot mount.
  webviewRuntime: ['updateRequired', 'update', 'exit', 'openFailed', 'recoveryFailed'],
  // Native resident menus resolve these keys through Rust's Labels adapter.
  systemStatus: [
    'openMain',
    'settings',
    'quit',
    'batteryCharging',
    'batteryDischarging',
    'batteryIdle',
    'fanValidReadings',
    'frequencyIdleReason',
    'frequencyInterval',
    'frequencyActive',
  ],
  navigation: [
    'overview',
    'system-optimization',
    'system-maintenance',
    'cleanup',
    'analysis',
    'large-files',
    'duplicate-files',
    'application-uninstall',
    'startup',
    'developer-environments',
    'open-file-holders',
    'memory-analysis',
    'stale-agent-sessions',
    'privacy',
    'history',
    'settings',
  ],
  errors: commandErrorCodes,
  errorTitles: commandErrorCodes,
  'folderPicker.standardFolders': ['downloads', 'documents', 'pictures', 'videos', 'music'],
  fileCategories: ['all', 'video', 'audio', 'document', 'installer', 'archive', 'image', 'aiModel', 'other'],
  'cleanup.categoryTitles': [
    'custom',
    'system',
    'userCache',
    'application',
    'browser',
    'development',
    'project',
    'xcode',
    'applicationOptimization',
    'ai',
    'container',
  ],
  'cleanup.categoryDescriptions': [
    'custom',
    'system',
    'userCache',
    'application',
    'browser',
    'development',
    'project',
    'xcode',
    'applicationOptimization',
    'ai',
    'container',
  ],
  'cleanup.worktree.states': [
    'merged',
    'stale',
    'dirty',
    'untracked',
    'locked',
    'unpushed',
    'notOnRemote',
    'localSecrets',
    'unknown',
  ],
  'cleanup.selectionState': ['all', 'partial', 'none'],
  'cleanup.selectionMode': ['label', 'smart', 'all', 'none', 'manual'],
  'applicationLeftovers.sources': [
    'sandboxContainer',
    'applicationSupport',
    'preferences',
    'logs',
    'savedState',
    'webData',
    'applicationScripts',
  ],
  applicationUninstall: [
    'all',
    'ready',
    'running',
    'unavailable',
    'applicationRunning',
    'requiresElevation',
    'readyForReview',
    'viewOnly',
    'orphanedRegistration',
  ],
  'applicationUninstall.componentKinds': [
    'applicationBinary',
    'nativeInstaller',
    'windowsAppPackage',
    'windowsMsiPackage',
    'windowsScoopPackage',
    'windowsChocolateyPackage',
    'windowsRegisteredUninstaller',
    'cache',
    'applicationSupport',
    'preferences',
    'logs',
    'savedState',
    'sandboxContainer',
    'webData',
  ],
  'applicationUninstall.executionModes': ['silent', 'interactive', 'externalClient'],
  'applicationUninstall.dateSources': [
    'spotlightLastUsed',
    'spotlightUsedDates',
    'foregroundObservation',
    'knowledgeUsage',
    'biomeFocus',
    'preferencesModified',
    'applicationDataModified',
    'cacheModified',
    'directoryModified',
    'packageReceipt',
    'directoryAdded',
    'spotlightAdded',
    'bundleCreated',
    'platformReported',
  ],
  'applicationUninstall.componentRisks': ['required', 'rebuildable', 'userData'],
  'duplicateFiles.keeperRuleLabels': ['shortestPath', 'shortestName', 'oldestModified', 'newestModified'],
  'settings.permissionStatus': ['notChecked', 'available', 'limited'],
  'startup.filters': ['all', 'enabled', 'disabled', 'leftover'],
  'startup.cleanup.openTools': ['services', 'taskScheduler'],
  'startup.sourceKinds': [
    'registryRun',
    'startupFolder',
    'scheduledTask',
    'service',
    'packagedStartupTask',
    'launchAgent',
    'launchDaemon',
    'loginItem',
    'backgroundTask',
    'embeddedItem',
    'advancedAutoRun',
  ],
  'startup.configuredStates': ['mixed', 'enabled', 'disabled', 'removed', 'unknown', 'notApplicable'],
  'startup.runtimeStates': ['running', 'stopped', 'loaded', 'unloaded', 'unknown'],
  'startup.trustStates': ['system', 'verified', 'invalid', 'unsigned', 'unknown'],
  'startup.scopes': ['currentUser', 'user', 'allUsers', 'machine', 'system'],
  'startup.diagnostics': [
    'accessDenied',
    'invalidData',
    'missingIdentity',
    'missingTarget',
    'missingApplication',
    'brokenLink',
    'strayFile',
    'stateUnavailable',
    'unsupportedFormat',
  ],
  'startup.leftover.reasons': ['missingExecutable', 'missingApplication', 'brokenPlistLink', 'strayFile'],
  'startup.change.descriptions': ['enabled', 'disabled', 'removed'],
  'startup.change.warnings': ['affectsOtherTriggers', 'itemCurrentlyRunning'],
  'startup.detail.startTiming': ['boot', 'userLogon', 'background', 'automatic'],
  'startup.change.skipReasons': [
    'alreadyInDesiredState',
    'catalogExpired',
    'itemChanged',
    'itemMissing',
    'stateUnknown',
    'unsupportedCapability',
    'requiresElevation',
    'targetUnavailable',
  ],
  'systemOptimization.categories': ['performance', 'productivity', 'privacy', 'storage', 'gaming', 'appearance'],
  'systemOptimization.categoryDescriptions': [
    'performance',
    'productivity',
    'privacy',
    'storage',
    'gaming',
    'appearance',
  ],
  'systemMaintenance.categories': ['systemRepair', 'searchAndInterface', 'network'],
  'systemMaintenance.statuses': ['healthy', 'recommended', 'available', 'unavailable'],
  'systemMaintenance.diagnostics': [
    'accessDenied',
    'applicationRunning',
    'checkFailed',
    'componentUnavailable',
    'toolUnavailable',
    'unsupportedVersion',
  ],
  'systemMaintenance.progress.phases': [
    'preparing',
    'waitingForAuthorization',
    'repairingComponentImage',
    'checkingSystemFiles',
    'checkingStartupDisk',
    'checkingSystemDisk',
    'rebuildingSearchIndex',
    'refreshingShellCaches',
    'restartingFinder',
    'restartingAudioService',
    'restartingServices',
    'repairingPrintQueue',
    'synchronizingTime',
    'rebuildingPerformanceCounters',
    'resettingStoreCache',
    'refreshingNetwork',
    'rebuildingAppAssociations',
    'repairingPermissions',
    'restoringDefaults',
    'verifying',
  ],
  'systemMaintenance.feedback': ['completed', 'started'],
  'systemMaintenance.feedback.failures': [
    'permissionDenied',
    'unsupported',
    'verificationFailed',
    'verificationPermissionDenied',
    'toolUnavailable',
    'serviceDisabled',
    'serviceUnavailable',
    'dependencyUnavailable',
    'serviceBusy',
    'timedOut',
    'platformFailure',
    'userCancelled',
  ],
  'privacy.categories': ['browserActivity', 'browserAccountState', 'applicationActivity', 'systemActivity'],
  'privacy.categoryDescriptions': ['browserActivity', 'browserAccountState', 'applicationActivity', 'systemActivity'],
  'privacy.kinds': [
    'browsingHistory',
    'downloadHistory',
    'cookies',
    'siteStorage',
    'sitePermissions',
    'sessions',
    'browserCache',
    'searchHistory',
    'websiteIcons',
    'frequentlyVisitedSites',
    'addressBarShortcuts',
    'savedPasswords',
    'autofillData',
    'currentClipboard',
    'clipboardHistory',
    'recentItems',
    'recentApplications',
    'applicationUsageHistory',
    'networkConnectionHistory',
    'folderViewHistory',
    'printerHistory',
    'shellHistory',
    'jumpLists',
    'runDialogHistory',
    'fileDialogHistory',
    'systemSearchHistory',
    'explorerPathHistory',
    'applicationCache',
    'applicationLogs',
    'applicationSessions',
    'editorLocalHistory',
    'recentDocuments',
    'recentProjects',
    'recentConnections',
    'playbackHistory',
    'recentPaths',
    'recentSearches',
  ],
  'privacy.capabilities': [
    'ready',
    'empty',
    'browserRunning',
    'applicationRunning',
    'permissionRequired',
    'unsupported',
    'schemaUnsupported',
    'unavailable',
  ],
  'privacy.impacts': ['low', 'workflow', 'signOut', 'crossDevice', 'dataLoss', 'unknown'],
  'privacy.result.statuses': ['cleared', 'unchanged', 'failed', 'cancelled'],
  'history.categories': [
    'deepCleanup',
    'largeFileCleanup',
    'duplicateFileCleanup',
    'applicationUninstall',
    'startupManagement',
    'systemOptimization',
    'privacyCleanup',
  ],
  'history.privacyStatuses': ['cleared', 'unchanged', 'failed', 'cancelled'],
  'history.startupStatuses': ['changed', 'unchanged', 'failed'],
  'history.startupFailureReasons': [
    'itemChanged',
    'permissionDenied',
    'userCancelled',
    'unsupported',
    'verificationFailed',
    'platformFailure',
  ],
  'history.systemOptimizationStatuses': ['changed', 'unchanged', 'failed'],
  'history.systemOptimizationFailureReasons': [
    'settingChanged',
    'permissionDenied',
    'userCancelled',
    'unsupported',
    'verificationFailed',
    'platformFailure',
  ],
  'history.applicationLeftoverReasons': [
    'candidateChanged',
    'ownerReappeared',
    'applicationRunning',
    'permanentDeleteFailed',
  ],
  'history.applicationLeftoverStatuses': ['previewed', 'completed', 'cancelled', 'failed'],
  'history.applicationUninstallReasons': [
    'applicationUnavailable',
    'applicationRunning',
    'processStateUnavailable',
    'catalogChanged',
    'componentUnavailable',
    'componentChanged',
    'unsupportedExecutor',
    'executionAborted',
    'permanentDeleteFailed',
    'recoveryRequired',
    'nativeInstallerFailed',
    'removalUnconfirmed',
    'nativeInstallerFailedAfterRemoval',
    'verificationFailed',
  ],
  'history.applicationUninstallStatuses': ['previewed', 'completed', 'failed'],
  'cleanupRules.categories': ['ai', 'custom', 'system', 'browser', 'container', 'dev', 'app'],
  'cleanupRules.actionMessages': ['blocked', 'previewed', 'completed', 'partial', 'failed'],
  'cleanupRules.actionReasons': [
    'runningProcesses',
    'itemsSkipped',
    'requiredToolUnavailable',
    'preflightFailed',
    'executionFailed',
    'verificationFailed',
    'cleanerUnavailable',
    'nameExclusionsUnsupported',
  ],
};

const dynamicKeys = new Set(
  Object.entries(dynamicKeyGroups).flatMap(([prefix, suffixes]) => suffixes.map(suffix => `${prefix}.${suffix}`))
);
const frontendCorpus = collectFiles(sourceRoot, sourceExtensions)
  .filter(path => !path.includes('/locales/') && !path.endsWith('.test.ts'))
  .map(path => readFileSync(path, 'utf8'))
  .join('\n');
const literalFrontendKeys = new Set(
  [...frontendCorpus.matchAll(/(['"`])([A-Za-z0-9][A-Za-z0-9_.-]*)\1/gu)].map(match => match[2])
);
const coreCatalogCorpus = collectFiles(coreRoot, new Set(['.rs', '.toml']))
  .filter(path => !path.includes('/tests/'))
  .map(path => readFileSync(path, 'utf8'))
  .join('\n');
const cleanupRuleIds = new Set(
  collectFiles(join(coreRoot, 'rules'), new Set(['.toml']))
    .map(path => /^id = "([^"]+)"/mu.exec(readFileSync(path, 'utf8'))?.[1])
    .filter(Boolean)
);

const violations = [];
for (const localePath of localePaths) {
  const text = readFileSync(join(projectRoot, localePath), 'utf8');
  for (const duplicate of duplicateJsonKeys(text)) {
    violations.push(
      `${localePath}:${duplicate.line}: duplicate locale key ${duplicate.path} (first defined at line ${duplicate.firstLine})`
    );
  }
  const resource = JSON.parse(text);
  // A missing catalog entry falls back to an English rule ID and hides its
  // description and impact, so every shipped rule needs complete UI text.
  for (const ruleId of cleanupRuleIds) {
    const entry = resource.cleanupRules?.entries?.[ruleId];
    for (const field of ['name', 'description', 'impact']) {
      if (typeof entry?.[field] !== 'string' || !entry[field].trim()) {
        violations.push(`${localePath}: missing cleanup rule ${ruleId}.${field}`);
      }
    }
  }
  for (const key of leafKeys(resource)) {
    if (
      literalFrontendKeys.has(key) ||
      dynamicKeys.has(key) ||
      cleanupRuleEntryIsUsed(key) ||
      systemSettingEntryIsUsed(key) ||
      systemMaintenanceEntryIsUsed(key)
    )
      continue;
    violations.push(`${localePath}: unused locale key ${key}`);
  }
}

if (violations.length > 0) {
  console.error('Locale usage validation failed:');
  for (const violation of violations) console.error(`- ${violation}`);
  process.exitCode = 1;
} else {
  console.log(`Locale fields are used and ${cleanupRuleIds.size} cleanup rules are translated`);
}

function cleanupRuleEntryIsUsed(key) {
  const match = /^cleanupRules\.entries\.(.+)\.(?:name|description|impact)$/u.exec(key);
  return Boolean(match && coreCatalogCorpus.includes(match[1]));
}

function systemSettingEntryIsUsed(key) {
  const match = /^systemOptimization\.items\.(.+)\.(?:name|description)$/u.exec(key);
  // Locale object keys replace the setting ID's dots because vue-i18n treats
  // dots as path separators. Catalog IDs never contain underscores, making
  // this projection reversible and keeping stale translations detectable.
  return Boolean(match && coreCatalogCorpus.includes(match[1].replaceAll('_', '.')));
}

function systemMaintenanceEntryIsUsed(key) {
  const match = /^systemMaintenance\.items\.(.+)\.(?:name|description)$/u.exec(key);
  // Maintenance IDs follow the same dot-to-underscore locale projection as system settings.
  // Looking the reconstructed ID up in the compiled Core catalog keeps removed tasks from
  // leaving stale translations while still allowing the UI to select item text dynamically.
  return Boolean(match && coreCatalogCorpus.includes(match[1].replaceAll('_', '.')));
}

function leafKeys(value, prefix = '') {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return [prefix];
  return Object.entries(value).flatMap(([key, child]) => leafKeys(child, prefix ? `${prefix}.${key}` : key));
}

function collectFiles(directory, extensions) {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return collectFiles(path, extensions);
    return entry.isFile() && extensions.has(extname(entry.name)) ? [path] : [];
  });
}
