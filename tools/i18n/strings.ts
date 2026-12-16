import { parseSync } from "oxc-parser";

export interface Finding {
  line: number;
  text: string;
}

const PROSE = /^[A-Z][\p{L}’'-]*\p{Ll}(?:[ ,][^\s]+)+[.!?…:]?$|^[A-Z][\p{Ll}’']+[.!?…]$|^\d+ \p{Ll}{2,}$/u;
const WORD = /^[A-Z][\p{Ll}’']+$/u;
const KEY_NAMES = new Set(["Up", "Down", "Left", "Right", "Return", "Tab", "Escape", "Home", "End", "Delete", "Insert", "Prior", "Next"]);
const LETTER = /\p{L}/u;
const SHOWN_AS = new Set(["Property.value", "ConditionalExpression.consequent", "ConditionalExpression.alternate", "ReturnStatement.argument", "LogicalExpression.right", "ArrowFunctionExpression.body", "JSXExpressionContainer.expression"]);
const UI_KEYS = new Set(["title", "label", "text", "subtitle", "description", "placeholder", "tooltip", "message", "body", "heading", "hint", "confirm", "cancel"]);
const QUIET_CALLS = /^(?:console\.\w+|Error|TypeError|RangeError)$/;

type Node = { type: string; start: number; [key: string]: unknown };

const lineAt = (content: string, index: number) => content.slice(0, index).split("\n").length;

function callee(node: Node): string {
  const target = node.callee as Node;
  if (target.type === "Identifier") return target.name as string;
  if (target.type === "MemberExpression") return `${callee({ callee: target.object } as Node)}.${(target.property as Node).name}`;
  return "";
}

function textOf(node: Node): string | null {
  if (node.type === "Literal" && typeof node.value === "string") return node.value;
  if (node.type === "TemplateLiteral") return (node.quasis as Node[]).map((quasi) => (quasi.value as { cooked: string }).cooked).join("X");
  return null;
}

function keyName(node: Node): string | null {
  const key = node.key as Node | undefined;
  if (!key) return null;
  if (key.type === "Identifier") return key.name as string;
  return key.type === "Literal" ? String(key.value) : null;
}

export function scriptStrings(file: string, content: string): Finding[] {
  const found: Finding[] = [];
  const add = (node: Node, text: string) => found.push({ line: lineAt(content, node.start), text });
  const visit = (node: unknown, quiet: boolean, place = "") => {
    if (Array.isArray(node)) return node.forEach((child) => visit(child, quiet, place));
    if (!node || typeof node !== "object" || typeof (node as Node).type !== "string") return;
    const current = node as Node;
    if (current.type === "ImportDeclaration" || current.type === "ExportAllDeclaration" || current.type === "TSLiteralType") return;
    const silenced = quiet || ((current.type === "CallExpression" || current.type === "NewExpression") && QUIET_CALLS.test(callee(current)));
    const text = textOf(current);
    if (text !== null && !silenced && (PROSE.test(text) || (WORD.test(text) && SHOWN_AS.has(place) && !KEY_NAMES.has(text)))) add(current, text);
    if (current.type === "JSXText") {
      const trimmed = (current.value as string).trim();
      if (LETTER.test(trimmed)) add(current, trimmed);
    }
    if (current.type === "JSXAttribute" && UI_KEYS.has(((current.name as Node).name as string) ?? "")) {
      const value = current.value as Node | null;
      const shown = value && textOf(value);
      if (shown && LETTER.test(shown) && !PROSE.test(shown)) add(value, shown);
    }
    if (current.type === "Property" && UI_KEYS.has(keyName(current) ?? "")) {
      const shown = textOf(current.value as Node);
      if (shown && /^[A-Z]/.test(shown) && !PROSE.test(shown)) add(current.value as Node, shown);
    }
    for (const [key, child] of Object.entries(current)) if (key !== "type") visit(child, silenced, `${current.type}.${key}`);
  };
  visit(parseSync(file, content).program, false);
  return found;
}

const RUST_LITERAL = /"((?:\\.|[^"\\\n])*)"/g;
const RUST_QUIET = /\b(?:eprintln!|println!|panic!|unreachable!|expect|assert\w*!?|format_err!)\s*\(|^\s*(?:\/\/|#\[|use )/;

export function rustStrings(content: string): Finding[] {
  const tests = content.indexOf("#[cfg(test)]");
  const code = tests >= 0 ? content.slice(0, tests) : content;
  const found: Finding[] = [];
  code.split("\n").forEach((line, index) => {
    if (RUST_QUIET.test(line)) return;
    for (const match of line.matchAll(RUST_LITERAL)) {
      const text = match[1]!;
      if (PROSE.test(text.replace(/\{[^}]*\}/g, "X")) && !text.includes("\\n")) found.push({ line: index + 1, text });
    }
  });
  return found;
}

export const hardCoded = (file: string, content: string): Finding[] => (file.endsWith(".rs") ? rustStrings(content) : scriptStrings(file, content));
