shader_type canvas_item;
// Treibender Nebel in groben Stufen.

uniform sampler2D rauschen : repeat_enable, filter_linear;
uniform vec4 farbe : source_color = vec4(0.62, 0.67, 0.7, 1.0);
uniform float dichte = 0.5;
// So stark läuft er mit der Welt mit, 0 steht am Bildschirm, 1 liegt fest in der Welt.
uniform float tiefe = 0.5;
uniform float tempo = 0.008;
// Bildhöhe (0 oben, 1 unten), ab der er dichter wird, und wo er voll ist.
uniform float beginn = 0.25;
uniform float voll = 0.8;
uniform float ueberall = 0.0;
// Wie sehr er unterhalb des Bodens wieder verschwindet.
uniform float unten_frei = 0.0;

float bayer(vec2 p) {
	vec2 a = mod(p, 4.0);
	vec2 b = floor(a * 0.5);
	vec2 c = mod(a, 2.0);
	float klein = c.x * 2.0 + c.y * 3.0 - 4.0 * c.x * c.y;
	float gross = b.x * 2.0 + b.y * 3.0 - 4.0 * b.x * b.y;
	return (klein * 4.0 + gross + 0.5) / 16.0;
}

varying vec2 ecke;

void vertex() {
	ecke = MODEL_MATRIX[3].xy;
}

void fragment() {
	// Das Raster hängt am Nebel. Hinge es am Bildschirm, würden die Punkte beim Laufen durcheinanderzittern.
	vec2 p = floor(UV * vec2(480.0, 270.0) + ecke * tiefe);
	vec2 q = p / vec2(512.0, 200.0);
	float n = texture(rauschen, q + vec2(TIME * tempo, 0.0)).r * 0.62;
	n += texture(rauschen, q * vec2(2.1, 1.7) + vec2(-TIME * tempo * 0.7, 0.37)).r * 0.38;
	float h = max(smoothstep(beginn, voll, UV.y), ueberall);
	h *= 1.0 - unten_frei * smoothstep(0.73, 0.94, UV.y);
	float a = dichte * h * mix(smoothstep(0.12, 0.85, n), 1.0, clamp(dichte - 0.55, 0.0, 1.0) * 1.3);
	a = floor(clamp(a, 0.0, 1.0) * 30.0 + bayer(p)) / 30.0;
	COLOR = vec4(farbe.rgb, a);
}
