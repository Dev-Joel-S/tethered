shader_type canvas_item;
// Tiefes, klares Wasser, in das man hineinschaut. Es legt sich nur blau über alles, verzogen wird dabei nichts.

uniform vec4 farbe : source_color = vec4(0.16, 0.5, 0.66, 1.0);
uniform vec4 hell : source_color = vec4(0.78, 0.97, 0.9, 1.0);
uniform float hoch = 200.0;
uniform float unruhe = 1.0;
uniform float dicht = 0.34;
// Hier steht Luft, in Weltkoordinaten von links oben bis rechts unten.
uniform vec4 luft[8];
uniform int luft_zahl = 0;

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
	float d = floor(UV.y * hoch);
	float muster = bayer(p) - 0.5;
	float t = clamp(d / 170.0, 0.0, 1.0);
	float a = dicht * (0.82 + 0.3 * t);
	vec3 f = mix(farbe.rgb * 1.12, farbe.rgb * 0.86, t);
	float schraeg = p.x + d * 0.5;
	float s = sin(schraeg * 0.031 - TIME * 0.13 + 1.7 * sin(schraeg * 0.009 + TIME * 0.05));
	s = pow(max(s, 0.0), 7.0) * (0.15 + 0.85 * t);
	s = floor(s * 5.0 + muster + 0.5) / 5.0;
	f = mix(f, hell.rgb, s * 0.7);
	a += s * 0.1;
	// Die Oberfläche: eine helle Linie, darunter noch ein paar Striche.
	float welle = floor(1.5 + unruhe * (0.8 * sin(p.x * 0.052 + TIME * 1.1) + 0.7 * sin(p.x * 0.021 - TIME * 0.7)));
	if (d < welle) {
		a = 0.0;
	} else if (d < welle + 1.0) {
		f = vec3(0.93, 1.0, 0.97);
		a = 0.85;
	} else if (d < welle + 6.0) {
		float strich = sin(p.x * 0.16 + d * 2.3 + TIME * 1.4) * sin(p.x * 0.045 - TIME * 0.5 + d);
		f = mix(f, hell.rgb, step(0.45, strich) * 0.8);
		a = max(a, 0.5);
	}
	for (int i = 0; i < luft_zahl; i++) {
		vec4 l = luft[i];
		if (p.x >= l.x && p.x < l.z && p.y >= l.y && p.y < l.w) {
			a = 0.0;
		}
	}
	COLOR = vec4(f, a);
}
