shader_type canvas_item;
// Farbkraft des Gebiets, Randabdunklung und feines Korn.
// Rot gehört dem Faden: Es behält immer seine volle Farbe.

uniform sampler2D bild : hint_screen_texture, filter_nearest;
uniform float farbkraft = 0.3;
uniform float vignette = 0.5;
uniform float korn = 0.018;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
	vec3 f = texture(bild, SCREEN_UV).rgb;
	float grau = dot(f, vec3(0.3, 0.56, 0.14));
	float faden = smoothstep(0.14, 0.3, f.r - max(f.g, f.b));
	vec3 blass = grau * mix(vec3(0.94, 1.0, 1.07), vec3(1.0), farbkraft);
	vec3 aus = mix(blass, f, farbkraft * 1.12);
	aus = mix(aus, f, faden);
	vec2 m = UV - 0.5;
	float rand = smoothstep(0.32, 0.85, length(m * vec2(1.0, 0.86)) * 1.25);
	aus *= 1.0 - rand * vignette * (1.0 - faden * 0.6);
	vec2 p = floor(UV * vec2(480.0, 270.0));
	aus += (zufall(p + floor(TIME * 12.0) * 7.31) - 0.5) * korn;
	COLOR = vec4(aus, 1.0);
}
