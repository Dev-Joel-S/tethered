shader_type canvas_item;
// Farbkraft des Gebiets, Randabdunklung und feines Korn.
// Rot gehört dem Faden: Es behält immer seine volle Farbe.

uniform sampler2D bild : hint_screen_texture, filter_nearest;
uniform float farbkraft = 0.3;
uniform float vignette = 0.5;
uniform float korn = 0.006;
// Licht der Tageszeit. Am Tag 1, nachts dunkel und blau.
uniform vec3 ton = vec3(1.0);
// Linke obere Bildecke in der Welt. Daran hängt das Raster der Laternen.
uniform vec2 ecke = vec2(0.0);
// Laternen im Bild: Ort in Bildpunkten, Halbmesser, Stärke. Dort bleibt es auch nachts hell.
uniform vec4 lampen[10];
uniform int lampen_zahl = 0;
// Wie sehr erleuchtete Fenster nachts leuchten.
uniform float fenster_hell = 0.85;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

float bayer(vec2 p) {
	vec2 a = mod(p, 4.0);
	vec2 b = floor(a * 0.5);
	vec2 c = mod(a, 2.0);
	float klein = c.x * 2.0 + c.y * 3.0 - 4.0 * c.x * c.y;
	float gross = b.x * 2.0 + b.y * 3.0 - 4.0 * b.x * b.y;
	return (klein * 4.0 + gross + 0.5) / 16.0;
}

void fragment() {
	vec3 f = texture(bild, SCREEN_UV).rgb;
	float grau = dot(f, vec3(0.3, 0.56, 0.14));
	float faden = smoothstep(0.14, 0.3, f.r - max(f.g, f.b));
	vec3 blass = grau * mix(vec3(0.94, 1.0, 1.07), vec3(1.0), farbkraft);
	vec3 aus = mix(blass, f, farbkraft * 1.12);
	aus = mix(aus, f, faden);
	vec2 p = floor(UV * vec2(480.0, 270.0));
	float hell = 0.0;
	for (int i = 0; i < lampen_zahl; i++) {
		vec2 weg = (UV * vec2(480.0, 270.0) - lampen[i].xy) / lampen[i].z;
		float s = clamp(1.0 - length(weg), 0.0, 1.0);
		hell += s * (2.0 - s) * lampen[i].w;
	}
	hell = clamp(floor(hell * 20.0 + bayer(floor(UV * vec2(480.0, 270.0) + ecke))) / 20.0, 0.0, 1.0);
	// Erleuchtete Fenster leuchten auch nachts.
	float fenster = smoothstep(0.74, 0.86, f.r) * smoothstep(0.18, 0.3, f.r - f.b);
	vec3 schein = mix(ton, vec3(1.0, 0.97, 0.86), max(hell, fenster * fenster_hell));
	aus *= mix(schein, vec3(1.0), faden * 0.8);
	vec2 m = UV - 0.5;
	float rand = smoothstep(0.32, 0.85, length(m * vec2(1.0, 0.86)) * 1.25);
	aus *= 1.0 - rand * vignette * (1.0 - faden * 0.6);
	aus += (zufall(p + floor(TIME * 12.0) * 7.31) - 0.5) * korn;
	COLOR = vec4(aus, 1.0);
}
