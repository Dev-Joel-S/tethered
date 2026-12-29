shader_type canvas_item;
// Eisblumen, die vom Rand hereinwachsen. In ganzen Spielpixeln, wie alles andere.

uniform float kalt = 0.0;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

float weich(vec2 p) {
	vec2 g = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(zufall(g), zufall(g + vec2(1.0, 0.0)), f.x), mix(zufall(g + vec2(0.0, 1.0)), zufall(g + vec2(1.0, 1.0)), f.x), f.y);
}

void fragment() {
	vec2 p = floor(UV * vec2(480.0, 270.0));
	vec2 r = min(p, vec2(479.0, 269.0) - p);
	float rand = min(r.x * 0.75, r.y);
	// Nadeln, die schräg zueinander stehen
	float a = abs(fract(weich(p * 0.035) * 3.0 + (p.x + p.y) * 0.02) - 0.5) * 2.0;
	float b = abs(fract(weich(p * 0.05 + 9.0) * 3.0 + (p.x - p.y) * 0.027) - 0.5) * 2.0;
	float eis = pow(1.0 - min(a, b), 2.0) * 0.7 + weich(p * 0.11) * 0.3;
	float weit = kalt * 58.0 * (0.35 + 1.0 * eis);
	float d = 1.0 - smoothstep(weit * 0.35, weit + 0.5, rand);
	COLOR = vec4(mix(vec3(0.62, 0.8, 0.93), vec3(0.95, 0.98, 1.0), eis), floor(d * 5.0) / 5.0 * 0.62 * step(0.01, kalt));
}
