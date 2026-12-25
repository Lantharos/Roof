import type { Key } from "@lantharos/adler";

export const isEnter = ({ key }: Key) => key === "Return" || key === "KP_Enter" || key === "ISO_Enter";
