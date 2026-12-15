import { kindOf, makeFolder, readText as read, removeTree, writeText as write } from '../../../platform/files.ts';
import { confinedPath, realPath } from './confined.ts';

export interface OwnFolders {
  readonly path: string;
  readonly dataPath: string;
}

export function deleteFile({ dataPath }: OwnFolders, path: string): void {
  const file = confinedPath([dataPath], path);
  if (file === realPath(dataPath)) throw new Error("The data folder itself can't be deleted");
  removeTree(file);
}

export function readText({ path: folder, dataPath }: OwnFolders, path: string): string | null {
  const file = confinedPath([folder, dataPath], path);
  return kindOf(file) === 'file' ? read(file) : null;
}

export async function writeText({ dataPath }: OwnFolders, path: string, text: string): Promise<void> {
  makeFolder(dataPath);
  await write(confinedPath([dataPath], path), text);
}
