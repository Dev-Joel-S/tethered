shader_type canvas_item;
// Wasser spiegelt, was darüber im Bild ist. Je tiefer die Zeile, desto unruhiger.

uniform sampler2D bild : hint_screen_texture, filter_nearest;
uniform vec4 farbe : source_color = vec4(0.2, 0.36, 0.42, 1.0);
// Höhe der Fläche in Spielpixeln.
uniform float hoch = 20.0;
uniform float spiegelung = 0.6;
// Wie viel man vom Grund sieht.
uniform float klar = 0.4;
uniform float unruhe = 1.0;
uniform float fliesst = 0.0;
uniform float breit = 200.0;
// So schräg sind die Ufer. Unten ist es schmaler als oben.
uniform float ufer = 0.0;

varying vec2 welt;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void vertex() {
	welt = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
	float d = floor(UV.y * hoch);
	float x = floor(welt.x) - floor(TIME * fliesst);
	float welle = sin(d * 1.1 - TIME * 1.9 + sin(x * 0.045 + TIME * 0.7) * 1.5);
	float v = floor(welle * (0.5 + d * 0.05) * unruhe + 0.5);
	vec3 oben = texture(bild, SCREEN_UV + vec2(v / 480.0, -(2.0 * d + 1.0) / 270.0)).rgb;
	vec3 grund = texture(bild, SCREEN_UV + vec2(v / 480.0, 0.0)).rgb;
	float tief = clamp(d / hoch, 0.0, 1.0);
	vec3 f = mix(farbe.rgb * (1.0 - 0.35 * tief), grund, klar * (1.0 - tief));
	f = mix(f, oben, spiegelung);
	// Kurze helle Striche, die kommen und gehen.
	float zelle = floor(x / 7.0 + d * 3.7);
	float blinkt = sin(TIME * (0.8 + zufall(vec2(zelle, d))) + 40.0 * zufall(vec2(d, zelle)));
	f += vec3(0.10, 0.11, 0.10) * step(0.93, blinkt) * unruhe * dot(oben, vec3(0.5));
	f += d < 1.0 ? vec3(0.09, 0.10, 0.09) : vec3(0.0);
	float rand = min(UV.x, 1.0 - UV.x) * breit;
	COLOR = vec4(f, step(d * ufer, rand));
}
