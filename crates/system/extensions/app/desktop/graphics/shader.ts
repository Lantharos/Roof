const outline = `
float outline_distance(vec2 point, vec4 rect, vec4 radii) {
  vec2 half_size = rect.zw * 0.5;
  vec2 offset = point - rect.xy - half_size;
  float r = offset.y < 0.0 ? (offset.x < 0.0 ? radii.x : radii.y) : (offset.x < 0.0 ? radii.w : radii.z);
  vec2 q = abs(offset) - half_size + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
float outline_corner_reach(vec4 rect, float r) { return min(r, min(rect.z, rect.w) * 0.5); }
float outline_corner_inset(vec4 rect, float r, float depth) {
  r = outline_corner_reach(rect, r);
  float delta = max(r - depth, 0.0);
  return r - sqrt(max(0.0, r * r - delta * delta));
}
`;

export function samplers(names: readonly string[]) {
  if (names.length > 8 || names.some(name => !/^[_a-zA-Z]\w*$/.test(name))) throw new Error('Invalid sampler names');
  return names.map((name, i) => `
layout(set=0,binding=${4 + i}) uniform texture2D roof_input_${i};
#define ${name} sampler2D(roof_input_${i}, roof_sampler)
`).join('');
}

export function shader(declarations: string, body: string) {
  const constants = new Map([...declarations.matchAll(/#define\s+(\w+)\s+(\d+)\b/g)].map(m => [m[1], Number(m[2])]));
  const slots = new Map<string, { offset: number; count: number }>();
  let length = 0;
  let definitions = '';
  const rest = declarations.replace(/uniform\s+(float|vec[234])\s+(\w+)(?:\[(\w+)\])?\s*;/g, (_, type, name, size) => {
    const count = size ? constants.get(size) ?? Number(size) : 1;
    if (!Number.isInteger(count) || count < 1 || length + count > 1024) throw new Error('Invalid uniform size for ' + name);
    slots.set(name, { offset: length * 4, count });
    if (!size) definitions += '#define ' + name + ' roof_values[' + length + '].' + 'xyzw'.slice(0, type === 'float' ? 1 : Number(type[3])) + '\n';
    length += count;
    return '';
  });
  let source = `#version 450
layout(location=0) in vec2 roof_uv;
layout(location=0) out vec4 roof_out;
layout(std140, set=0, binding=3) uniform RoofBlock { vec4 roof_values[${length}]; };
${definitions}
${outline}
${rest}
void main() {
${body}
}
`;
  source = source.replace(/\btexture2D\s*\(/g, 'texture(');
  for (const [, type, name] of declarations.matchAll(/uniform\s+(float|vec[234])\s+(\w+)\[/g)) {
    const index = slots.get(name)!.offset / 4;
    const swizzle = type === 'float' ? 'x' : 'xyzw'.slice(0, Number(type[3]));
    source = source.replace(new RegExp('\\b' + name + '\\[([^\\]]+)\\]', 'g'), 'roof_values[' + index + ' + ($1)].' + swizzle);
  }
  return {
    source,
    offset(name: string) { return slots.get(name)!.offset; },
    buffer() {
      const data = new Array<number>(length * 4).fill(0);
      function uniformArray(name: string, components: number, values: readonly number[]) {
        const field = slots.get(name);
        if (!field) return;
        const count = Math.min(field.count * components, values.length);
        for (let i = 0; i < count; i++) data[field.offset + Math.floor(i / components) * 4 + i % components] = values[i];
      }
      return { data, uniformArray, uniform(name: string, ...values: number[]) { uniformArray(name, values.length, values); } };
    },
  };
}
