shader_type canvas_item;
// Schneetreiben in vier Tiefen. Je dichter der Sturm, desto schräger, und umso weniger sieht man.

uniform float menge = 0.1;
uniform float dicht = 0.0;
uniform vec2 ecke = vec2(0.0);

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
	vec2 q = floor(UV * vec2(480.0, 270.0));
	float a = 0.0;
	for (int i = 0; i < 4; i++) {
		float nah = float(i);
		float tief = 0.35 + 0.28 * nah;
		vec2 wind = vec2(-mix(16.0, 310.0, dicht), mix(26.0, 95.0, dicht)) * (0.6 + 0.3 * nah);
		vec2 p = q + floor(ecke * tief) - floor(TIME * wind);
		p.x += floor(5.0 * sin(TIME * 0.9 + nah * 2.0 + floor(p.y / 24.0)));
		float weit = 23.0 - 2.0 * nah;
		vec2 z = floor(p / weit);
		vec2 r = p - z * weit;
		float w = zufall(z + nah * 17.0);
		vec2 ort = floor(vec2(zufall(z + 3.1), zufall(z + 7.7)) * (weit - 6.0));
		float lang = 1.0 + floor(nah * 0.6) + floor(dicht * 4.0);
		float hoch = 1.0 + floor(nah * 0.5);
		vec2 d = r - ort;
		float da = step(0.0, d.x) * step(d.x, lang - 0.5) * step(0.0, d.y) * step(d.y, hoch - 0.5);
		a = max(a, da * step(w, menge) * (0.45 + 0.16 * nah));
	}
	float zieht = weich(vec2((q.x + floor(ecke.x) + TIME * 210.0) / 130.0, (q.y + floor(ecke.y)) / 46.0));
	// Dicht um ihn herum sieht man noch etwas, weiter weg nicht mehr.
	float weg = clamp((length((q - vec2(240.0, 165.0)) * vec2(1.0, 1.35)) - 34.0) / 150.0, 0.0, 1.0);
	float schleier = dicht * (0.3 + 0.62 * weg) * (0.78 + 0.34 * zieht);
	schleier = floor(schleier * 14.0) / 14.0;
	vec3 grau = vec3(0.8, 0.87, 0.93);
	float gesamt = schleier + a * (1.0 - schleier);
	COLOR = vec4(mix(grau, vec3(0.98, 0.99, 1.0), a), clamp(gesamt, 0.0, 0.97));
}
