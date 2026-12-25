// @vitest-environment happy-dom

import { mount } from '@vue/test-utils';
import { afterEach, describe, expect, it } from 'vitest';
import { nextTick } from 'vue';

import MdFileEntryContextMenu from '@/components/custom/md-file-entry-context-menu.vue';
import { i18n } from '@/i18n';

import MdDuplicateSelectionMenuItems from './md-duplicate-selection-menu-items.vue';

afterEach(() => {
  document.body.innerHTML = '';
});

async function openMenu(hasSelection: boolean) {
  const events: unknown[][] = [];
  const wrapper = mount(
    {
      components: { MdFileEntryContextMenu, MdDuplicateSelectionMenuItems },
      setup: () => ({ hasSelection, record: (...event: unknown[]) => events.push(event) }),
      template: `
        <MdFileEntryContextMenu entry-key="/scan/a/b/file">
          <span class="row">File</span>
          <template #additional-items>
            <MdDuplicateSelectionMenuItems
              parent-path="/scan/a/b" :roots="['/scan']" :disabled="false" :has-selection="hasSelection"
              @select-folder="record('folder', $event)"
              @select-rule="record('rule', $event)"
              @invert="record('invert')"
            />
          </template>
        </MdFileEntryContextMenu>`,
    },
    { attachTo: document.body, global: { plugins: [i18n] } }
  );
  await wrapper.get('.row').trigger('contextmenu');
  await nextTick();
  return { wrapper, events };
}

function menuItem(text: string): HTMLElement {
  const item = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(element =>
    element.textContent?.includes(text)
  );
  if (!item) throw new Error(`Menu item not found: ${text}`);
  return item;
}

describe('duplicate selection menu items', () => {
  it('offers the containing folders and selects the chosen one', async () => {
    const { wrapper, events } = await openMenu(false);
    menuItem('Select all within').click();
    await nextTick();
    await nextTick();
    const folders = [...document.querySelectorAll('[role="menuitem"]')]
      .map(element => element.textContent?.trim())
      .filter(text => text?.startsWith('/'));
    expect(folders).toEqual(['/scan/a/b', '/scan/a', '/scan']);
    menuItem('/scan/a/b').click();
    await nextTick();
    expect(events).toEqual([['folder', '/scan/a/b']]);
    wrapper.unmount();
  });

  it('maps newer copies to keeping the oldest and disables inversion without a selection', async () => {
    const { wrapper, events } = await openMenu(false);
    expect(menuItem('Invert selection').hasAttribute('data-disabled')).toBe(true);
    menuItem('Select newer copies').click();
    await nextTick();
    expect(events).toEqual([['rule', 'oldestModified']]);
    wrapper.unmount();
  });
});
