shader_type canvas_item;
// Regen in drei Tiefen, schräg im Wind.

uniform float staerke = 0.0;
uniform float schraeg = 0.35;
uniform float kamera = 0.0;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void fragment() {
	float a = 0.0;
	for (int i = 0; i < 3; i++) {
		float nah = float(i);
		vec2 p = floor(UV * vec2(480.0, 270.0) + vec2(kamera * (0.5 + 0.35 * nah), 0.0));
		float x = p.x + floor(p.y * schraeg);
		float spalte = floor(x / 3.0);
		float z = zufall(vec2(spalte, nah + 1.0));
		float weit = 90.0 + 130.0 * zufall(vec2(nah, spalte));
		float y = mod(p.y - floor(TIME * (300.0 + 120.0 * nah)) + z * 911.0, weit);
		float strich = step(y, 5.0 + 4.0 * nah) * step(mod(x, 3.0), 0.5);
		a = max(a, strich * step(z, staerke) * (0.2 + 0.12 * nah));
	}
	COLOR = vec4(0.78, 0.85, 0.9, a);
}
