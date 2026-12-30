shader_type canvas_item;
// Die Luft wird knapp: Vom Rand her wird es dunkel und eng, und mit jedem Herzschlag zieht es sich kurz zusammen.
// In ganzen Spielpixeln, wie alles andere.

uniform float knapp = 0.0;
uniform float schlag = 0.0;

void fragment() {
	vec2 p = floor(UV * vec2(480.0, 270.0));
	vec2 m = (p - vec2(239.5, 134.5)) / vec2(276.0, 176.0);
	float weg = length(m);
	float eng = knapp * (0.66 + 0.12 * schlag);
	// Ein Schachbrett zwischen den Stufen, damit man keine Ringe sieht.
	float muster = mod(p.x + p.y, 2.0) * 0.5;
	float d = smoothstep(1.02 - eng, 1.32 - eng * 0.9, weg);
	d = floor(d * 8.0 + muster) / 8.0;
	COLOR = vec4(0.01, 0.03, 0.06, min(d, 1.0) * 0.94 * smoothstep(0.0, 0.25, knapp));
}
