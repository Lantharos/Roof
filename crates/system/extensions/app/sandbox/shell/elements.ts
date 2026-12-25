import type { DesktopWidget, DesktopWidgetOptions, ElementLayout, Taskbar, TaskbarElement, TaskbarElementOptions, View, WidgetLayout, Widgets } from '@luft/extension-api';
import type { Stub } from './accept.ts';

const EMPTY: View = { type: 'row', children: [] };

type Asked<Layout> = (layout: Layout) => Promise<unknown>;

export const elementAnchors = new WeakMap<object, TaskbarElement>();

interface Known {
  view: View;
  generation: number;
  shown: boolean;
  outdated: boolean;
}

/**
 * Views the sandboxed extension draws for each layout, asked for once each and kept until it changes them.
 * A layout nothing has shown since its view arrived is only asked for again when something shows it.
 */
class Views<Layout> {
  private readonly known = new Map<string, Known>();
  private readonly asked = new Map<string, number>();
  private generation = 0;

  constructor(private ask: Asked<Layout> | null, private readonly arrived: () => void) {}

  get asking(): Asked<Layout> | null {
    return this.ask;
  }

  get(layout: Layout): View | null {
    if (!this.ask) return null;
    const key = JSON.stringify(layout);
    const known = this.known.get(key);
    if (!known) {
      if (!this.asked.has(key)) this.fetch(key, layout);
      return null;
    }
    known.shown = true;
    if (known.outdated) {
      known.outdated = false;
      this.fetch(key, layout);
    }
    return known.view;
  }

  replace(ask: Asked<Layout> | null): void {
    this.ask = ask;
    this.generation++;
    if (!ask) {
      this.known.clear();
      this.asked.clear();
      return;
    }
    for (const key of new Set([...this.known.keys(), ...this.asked.keys()])) {
      const known = this.known.get(key);
      if (known && !known.shown && !this.asked.has(key)) known.outdated = true;
      else this.fetch(key, JSON.parse(key) as Layout);
    }
  }

  private fetch(key: string, layout: Layout): void {
    const generation = this.generation;
    const settled = () => {
      if (this.asked.get(key) === generation) this.asked.delete(key);
    };
    this.asked.set(key, generation);
    this.ask!(layout).then(view => {
      settled();
      if (!this.ask || generation < (this.known.get(key)?.generation ?? -1)) return;
      this.known.set(key, { view: view as View, generation, shown: false, outdated: false });
      this.arrived();
    }, settled);
  }
}

type Changes = Partial<Omit<TaskbarElementOptions, 'key' | 'content' | 'expanded'>> & { content?: Stub; expanded?: Stub | null };
type Shown = Partial<Omit<TaskbarElementOptions, 'key'>>;

export function sandboxedElement(taskbar: Taskbar, options: TaskbarElementOptions & { content: Stub; expanded?: Stub }) {
  let real: TaskbarElement | null = null;
  const refresh = () => real?.refresh();
  const content = new Views<ElementLayout>(options.content, refresh);
  const expanded = new Views<ElementLayout>(options.expanded ?? null, refresh);
  const compactView = (layout: ElementLayout) => content.get(layout) ?? EMPTY;
  const expandedView = (layout: ElementLayout) => expanded.get(layout) ?? compactView(layout);
  real = taskbar.addElement({
    ...options,
    content: compactView,
    expanded: options.expanded && expandedView,
  });
  const element = {
    update: (changes: Changes) => {
      const { content: newContent, expanded: newExpanded, ...rest } = changes;
      const shown: Shown = rest;
      content.replace(newContent ?? content.asking);
      if ('expanded' in changes) shown.expanded = newExpanded ? expandedView : undefined;
      expanded.replace('expanded' in changes ? newExpanded ?? null : expanded.asking);
      real!.update(shown);
    },
    refresh: () => {
      content.replace(content.asking);
      expanded.replace(expanded.asking);
    },
    dispose: () => real!.dispose(),
  };
  elementAnchors.set(element, real);
  return element;
}

type WidgetChanges = Partial<Omit<DesktopWidgetOptions, 'key' | 'sizes' | 'content'>> & { content?: Stub };

export function sandboxedWidget(widgets: Widgets, options: DesktopWidgetOptions & { content: Stub }) {
  let real: DesktopWidget | null = null;
  const content = new Views<WidgetLayout>(options.content, () => real?.refresh());
  real = widgets.add({ ...options, content: layout => content.get(layout) ?? EMPTY });
  return {
    update: ({ content: newContent, ...rest }: WidgetChanges) => {
      content.replace(newContent ?? content.asking);
      real!.update(rest);
    },
    refresh: () => content.replace(content.asking),
    dispose: () => real!.dispose(),
  };
}
