
import { annotationKey, type Catalog, type Item } from './catalog.ts';

type Annotation = [keywords: string | null, ...names: string[]];

function apply(item: Item, [keywords, ...names]: Annotation): void {
  if (keywords !== null) item.keywords = keywords;
  if (!names.length) return;
  if (item.kind === 'emoji') item.name = names[names.length - 1];
  else item.aliases.push(...names);
}

export function annotate(catalog: Catalog, files: Record<string, Annotation>[]) {
  const emoji = new Map(catalog.items.filter(item => item.kind === 'emoji').map(item => [annotationKey(item.text), item]));
  for (const file of files) {
    for (const [text, annotation] of Object.entries(file)) {
      const picture = emoji.get(text);
      const character = catalog.find(text);
      if (picture) apply(picture, annotation);
      if (character && character !== picture) apply(character, annotation);
    }
  }
}
