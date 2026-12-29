shader_type canvas_item;
// Das Blau ganz hinten unter Wasser. Der helle Sand wirft die Sonne zurück, deshalb kommt das Licht von unten.

uniform vec4 oben : source_color = vec4(0.29, 0.66, 0.79, 1.0);
uniform vec4 mitte : source_color = vec4(0.20, 0.55, 0.72, 1.0);
uniform vec4 unten : source_color = vec4(0.72, 0.93, 0.87, 1.0);
uniform float hoch = 420.0;

varying vec2 welt;

float bayer(vec2 p) {
	vec2 a = mod(p, 4.0);
	vec2 b = floor(a * 0.5);
	vec2 c = mod(a, 2.0);
	float klein = c.x * 2.0 + c.y * 3.0 - 4.0 * c.x * c.y;
	float gross = b.x * 2.0 + b.y * 3.0 - 4.0 * b.x * b.y;
	return (klein * 4.0 + gross + 0.5) / 16.0;
}

void vertex() {
	welt = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
	vec2 p = floor(welt);
	float d = p.y - 200.0;
	float muster = bayer(p) - 0.5;
	float t = clamp(d / 190.0, 0.0, 1.0);
	float v = floor(t * 16.0 + muster + 0.5) / 16.0;
	vec3 f = v < 0.4 ? mix(oben.rgb, mitte.rgb, v / 0.4) : mix(mitte.rgb, unten.rgb, (v - 0.4) / 0.6);
	// Bahnen aus Licht, unten breit, oben laufen sie aus.
	float schraeg = p.x * 0.9 + d * 0.42;
	float s = sin(schraeg * 0.023 + TIME * 0.11 + 1.9 * sin(schraeg * 0.0071 - TIME * 0.06));
	s = pow(max(s, 0.0), 5.0) * (0.25 + 0.75 * t);
	s = floor(s * 6.0 + muster + 0.5) / 6.0;
	f = mix(f, vec3(0.90, 1.0, 0.94), s * 0.42);
	// Dicht unter der Oberfläche zittert ein Netz.
	float netz = abs(sin(p.x * 0.07 + 1.6 * sin(d * 0.16 + TIME * 0.7)) * sin(p.x * 0.043 - d * 0.2 - TIME * 0.5));
	f += vec3(0.16, 0.18, 0.15) * step(netz, 0.05) * clamp(1.0 - d / 46.0, 0.0, 1.0);
	COLOR = vec4(f, 1.0);
}
