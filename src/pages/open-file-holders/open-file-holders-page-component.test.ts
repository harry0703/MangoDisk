// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils';
import { createPinia } from 'pinia';
import { createI18n } from 'vue-i18n';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import Page from './index.vue';
import type { OpenFileHoldersResult } from '@/lib/models/filesystem/open-file-holders';
import { OpenFileHolderService } from '@/lib/services/filesystem/open-file-holder-service';
import { OperatingSystemService } from '@/lib/services/settings/operating-system-service';
import en from '@/locales/en-US.json';

vi.mock('@/lib/services/filesystem/open-file-holder-service', () => ({
  OpenFileHolderService: { find: vi.fn() },
}));
vi.mock('@/lib/services/storage/folder-selection-service', () => ({ FolderSelectionService: { select: vi.fn() } }));
vi.mock('@/lib/services/filesystem/file-manager-service', () => ({ FileManagerService: { reveal: vi.fn() } }));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({ LoggerService: { warn: vi.fn() } }));
vi.mock('@/lib/services/settings/operating-system-service', () => ({
  OperatingSystemService: { isMacOs: vi.fn(() => true), isWindows: () => false, isLinux: () => false },
}));

const found: OpenFileHoldersResult = {
  schemaVersion: 1,
  path: '/Users/me/Library/Containers/net.whatsapp.WhatsApp',
  elapsedMs: 4,
  holders: [
    {
      pid: 3544,
      command: 'ServiceExtension',
      executablePath:
        '/Applications/WhatsApp.app/Contents/PlugIns/ServiceExtension.appex/Contents/MacOS/ServiceExtension',
      applicationPath: '/Applications/WhatsApp.app',
      openFileCount: 3,
      samplePaths: ['/Users/me/Library/Containers/net.whatsapp.WhatsApp/Data/x.sqlite'],
    },
    {
      pid: 100,
      command: 'WhatsApp',
      executablePath: '/Applications/WhatsApp.app/Contents/MacOS/WhatsApp',
      applicationPath: '/Applications/WhatsApp.app',
      openFileCount: 25,
      samplePaths: ['/a'],
    },
    {
      pid: 200,
      command: 'node',
      executablePath: '/usr/local/bin/node',
      applicationPath: null,
      openFileCount: 4,
      samplePaths: [],
    },
  ],
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(OperatingSystemService.isMacOs).mockReturnValue(true);
  vi.mocked(OpenFileHolderService.find).mockResolvedValue(found);
});

function render() {
  return mount(Page, {
    global: {
      plugins: [createPinia(), createI18n({ legacy: false, locale: 'en-US', messages: { 'en-US': en } })],
      stubs: { MdIcon: true, MdIconAction: true, MdNativeFileIcon: true },
    },
  });
}

async function searchPath(wrapper: ReturnType<typeof render>) {
  await wrapper.find('input').setValue(found.path);
  await wrapper.find('form').trigger('submit');
  await flushPromises();
}

describe('open files page', () => {
  it('searches nothing until a path is entered', async () => {
    const wrapper = render();
    await wrapper.find('form').trigger('submit');
    await flushPromises();

    expect(OpenFileHolderService.find).not.toHaveBeenCalled();
    expect(wrapper.text()).toContain('Find what holds a file, folder, or volume');
  });

  it('groups every process of an application under it, as Activity Monitor does', async () => {
    const wrapper = render();
    await searchPath(wrapper);

    expect(OpenFileHolderService.find).toHaveBeenCalledWith(found.path);
    const text = wrapper.text();
    expect(text).toContain(`Holding ${found.path}`);
    expect(text).toContain('2 apps · 3 processes · 32 open files');
    expect(text).toContain('WhatsApp');
    expect(text).toContain('node');
    expect(text).not.toContain('ServiceExtension');

    await wrapper.findAll('[aria-expanded]')[0].trigger('click');

    expect(wrapper.text()).toContain('ServiceExtension');
    expect(wrapper.text()).toContain('PID 3544');
    expect(wrapper.text()).toContain('x.sqlite');
  });

  it('explains an empty result', async () => {
    vi.mocked(OpenFileHolderService.find).mockResolvedValue({ ...found, holders: [] });
    const wrapper = render();
    await searchPath(wrapper);

    expect(wrapper.text()).toContain('Nothing is holding this path');
  });

  it('shows an unavailable state instead of the lookup outside macOS', async () => {
    vi.mocked(OperatingSystemService.isMacOs).mockReturnValue(false);
    const wrapper = render();
    await flushPromises();

    expect(wrapper.find('form').exists()).toBe(false);
    expect(wrapper.text()).toContain('Not available on this platform');
  });
});
