import { createMemo } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

const state = feed<{ shown: boolean; entered: string }>("board");
export const boardShown = createMemo(() => state()?.shown ?? false);
export const entered = () => state()?.entered ?? "";
export const trackBoard = (progress: number) => post("board", progress);
export const setBoard = (shown: boolean) => post("board", shown);
export const enterWindow = (identifier: string) => post("board", identifier);
