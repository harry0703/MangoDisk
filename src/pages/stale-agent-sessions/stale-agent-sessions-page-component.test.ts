// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils';
import { createPinia } from 'pinia';
import { createI18n } from 'vue-i18n';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import Page from './index.vue';
import type {
  SessionTerminationResult,
  StaleAgentSessionsResult,
} from '@/lib/models/system-resources/stale-agent-sessions';
import { StaleAgentSessionService } from '@/lib/services/system-resources/stale-agent-session-service';
import en from '@/locales/en-US.json';

vi.mock('@/lib/services/system-resources/stale-agent-session-service', () => ({
  StaleAgentSessionService: { scan: vi.fn(), terminate: vi.fn() },
}));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({ LoggerService: { warn: vi.fn() } }));
vi.mock('@/lib/services/settings/operating-system-service', () => ({
  OperatingSystemService: { isMacOs: () => true, isWindows: () => false, isLinux: () => false },
}));

const session = {
  rootPid: 100,
  rootStartedAtMs: 1_700_000_000_000,
  kind: 'codex' as const,
  command: 'codex --no-daemon',
  ageSeconds: 20 * 86_400,
  childCount: 2,
  residentBytes: 300 * 1024 * 1024,
  processes: [
    { pid: 100, parentPid: 1, name: 'codex', command: 'codex --no-daemon', residentBytes: 100 * 1024 * 1024, depth: 0 },
    {
      pid: 101,
      parentPid: 100,
      name: 'npm',
      command: 'npm exec @upstash/context7-mcp',
      residentBytes: 100 * 1024 * 1024,
      depth: 1,
    },
    { pid: 102, parentPid: 101, name: 'node', command: 'node context7', residentBytes: 100 * 1024 * 1024, depth: 2 },
  ],
};
const found: StaleAgentSessionsResult = { schemaVersion: 1, supported: true, sessions: [session], elapsedMs: 1100 };
const terminated: SessionTerminationResult = {
  schemaVersion: 1,
  operationId: 'op',
  rootPid: 100,
  status: 'completed',
  elapsedMs: 40,
  processes: [
    { pid: 102, name: 'node', outcome: 'terminated' },
    { pid: 101, name: 'npm', outcome: 'killed' },
    { pid: 100, name: 'codex', outcome: 'identityChanged' },
  ],
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(StaleAgentSessionService.scan).mockResolvedValue(found);
});

function render() {
  return mount(Page, {
    global: {
      plugins: [createPinia(), createI18n({ legacy: false, locale: 'en-US', messages: { 'en-US': en } })],
      stubs: { MdIcon: true, MdConfirmDialog: true },
    },
  });
}

const buttonByText = (wrapper: ReturnType<typeof render>, text: string) =>
  wrapper.findAll('button').find(button => button.text() === text);

async function scan(wrapper: ReturnType<typeof render>) {
  await buttonByText(wrapper, 'Scan')!.trigger('click');
  await flushPromises();
}

describe('stale agent sessions page', () => {
  it('scans only when asked and summarizes each session', async () => {
    const wrapper = render();
    await flushPromises();
    expect(StaleAgentSessionService.scan).not.toHaveBeenCalled();
    expect(wrapper.text()).toContain('Find forgotten agent sessions');

    await scan(wrapper);

    const text = wrapper.text();
    expect(text).toContain('1 sessions · 3 processes · 300');
    expect(text).toContain('Codex');
    expect(text).toContain('20 days old');
    expect(text).toContain('2 child processes');
    expect(text).toContain('codex --no-daemon');
    expect(text).not.toContain('context7-mcp');

    await wrapper.findAll('[aria-expanded]')[0].trigger('click');

    expect(wrapper.text()).toContain('npm exec @upstash/context7-mcp');
    expect(wrapper.text()).toContain('PID 102');
  });

  it('terminates the session only after confirmation, reports each process, then rescans', async () => {
    vi.mocked(StaleAgentSessionService.terminate).mockResolvedValue(terminated);
    vi.mocked(StaleAgentSessionService.scan)
      .mockResolvedValueOnce(found)
      .mockResolvedValueOnce({
        ...found,
        sessions: [],
      });
    const wrapper = render();
    await scan(wrapper);
    await buttonByText(wrapper, 'Terminate session')!.trigger('click');

    expect(StaleAgentSessionService.terminate).not.toHaveBeenCalled();
    wrapper.findComponent({ name: 'MdConfirmDialog' }).vm.$emit('confirm');
    await flushPromises();

    expect(StaleAgentSessionService.terminate).toHaveBeenCalledWith(
      expect.objectContaining({ rootPid: 100, rootStartedAtMs: 1_700_000_000_000 })
    );
    expect(StaleAgentSessionService.scan).toHaveBeenCalledTimes(2);
    const text = wrapper.text();
    expect(text).toContain('The session has stopped');
    expect(text).toContain('Force-ended');
    expect(text).toContain('Skipped: the process ID now belongs to another process');
    expect(text).toContain('No forgotten sessions');
  });

  it('keeps a partial result visible and warns that processes still run', async () => {
    vi.mocked(StaleAgentSessionService.terminate).mockResolvedValue({
      ...terminated,
      status: 'partial',
      processes: [{ pid: 100, name: 'codex', outcome: 'stillRunning' }],
    });
    const wrapper = render();
    await scan(wrapper);
    await buttonByText(wrapper, 'Terminate session')!.trigger('click');
    wrapper.findComponent({ name: 'MdConfirmDialog' }).vm.$emit('confirm');
    await flushPromises();

    expect(wrapper.text()).toContain('Some processes are still running');
  });

  it('explains an empty result and an unsupported platform', async () => {
    vi.mocked(StaleAgentSessionService.scan).mockResolvedValue({ ...found, sessions: [] });
    const empty = render();
    await scan(empty);
    expect(empty.text()).toContain('No forgotten sessions');

    vi.mocked(StaleAgentSessionService.scan).mockResolvedValue({ ...found, supported: false, sessions: [] });
    const unsupported = render();
    await scan(unsupported);
    expect(unsupported.text()).toContain('Not available on this system');
  });
});
