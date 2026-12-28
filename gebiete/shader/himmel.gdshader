shader_type canvas_item;
// Verlauf in groben Stufen mit Bayer-Muster, dazu ein matter Lichtfleck.

uniform vec4 oben : source_color = vec4(0.4, 0.45, 0.5, 1.0);
uniform vec4 unten : source_color = vec4(0.62, 0.67, 0.7, 1.0);
uniform vec4 licht : source_color = vec4(0.8, 0.84, 0.86, 1.0);
uniform vec2 licht_ort = vec2(330.0, 90.0);
uniform float licht_radius = 150.0;
uniform float licht_staerke = 0.35;
uniform float stufen = 14.0;
// Nur nachts, 0 bis 1.
uniform float sterne = 0.0;
// Mitte und Halbmesser der Sonne, 0 heißt keine.
uniform vec3 sonne = vec3(0.0);

float bayer(vec2 p) {
	vec2 a = mod(p, 4.0);
	vec2 b = floor(a * 0.5);
	vec2 c = mod(a, 2.0);
	float klein = c.x * 2.0 + c.y * 3.0 - 4.0 * c.x * c.y;
	float gross = b.x * 2.0 + b.y * 3.0 - 4.0 * b.x * b.y;
	return (klein * 4.0 + gross + 0.5) / 16.0;
}

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
	vec2 p = floor(UV * vec2(480.0, 270.0));
	float muster = bayer(p) - 0.5;
	float v = floor(clamp(UV.y * 1.25, 0.0, 1.0) * stufen + muster + 0.5) / stufen;
	float fleck = clamp(1.0 - distance(p, licht_ort) / licht_radius, 0.0, 1.0);
	fleck = floor(fleck * fleck * 8.0 + muster + 0.5) / 8.0;
	vec3 f = mix(oben.rgb, unten.rgb, clamp(v, 0.0, 1.0));
	f = mix(f, licht.rgb, fleck * licht_staerke);
	float stern = step(0.9972, zufall(p)) * (0.35 + 0.65 * zufall(p.yx));
	stern *= 0.75 + 0.25 * sin(TIME * (0.6 + 2.0 * zufall(p + 3.0)) + p.x);
	f += vec3(0.75, 0.82, 0.9) * stern * sterne * (1.0 - UV.y);
	if (sonne.z > 0.0) {
		float weg = distance(p, sonne.xy) / sonne.z;
		float hof = clamp(1.6 - 0.35 * weg, 0.0, 1.0);
		hof = floor(hof * hof * 9.0 + muster + 0.5) / 9.0;
		f = mix(f, licht.rgb, hof * 0.5);
		f = mix(f, vec3(1.0, 0.98, 0.86), step(weg, 1.0));
	}
	COLOR = vec4(f, 1.0);
}
