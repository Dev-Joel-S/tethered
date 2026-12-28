shader_type canvas_item;
// Biegt Halme im Pixelraster: unten fest, oben beweglich.

uniform float ruhig = 0.4;
uniform float boe = 0.0;
uniform float front = 0.0;
uniform float er = 0.0;
uniform float druck = 0.0;
uniform float sie = 0.0;
uniform float ihr_druck = 0.0;

varying vec2 welt;
varying vec4 ton;

void vertex() {
	ton = COLOR;
	welt = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
	vec2 g = 1.0 / TEXTURE_PIXEL_SIZE;
	vec2 t = floor(UV * g);
	float h = 1.0 - (t.y + 0.5) / g.y;
	float x = floor(welt.x);
	float biegung = (sin(TIME * 1.3 + x * 0.021) * 2.4 + sin(TIME * 2.3 + x * 0.061)) * ruhig;
	float s = boe * smoothstep(front - 46.0, front + 46.0, x);
	biegung -= s * (12.0 + 3.0 * sin(TIME * 11.0 + x * 0.08));
	float d = x - er;
	biegung += druck * sign(d) * 8.0 * exp(-d * d / 110.0);
	float k = x - sie;
	biegung += ihr_druck * sign(k) * 7.0 * exp(-k * k / 80.0);
	float unten = druck * exp(-d * d / 60.0) + ihr_druck * exp(-k * k / 46.0);
	float runter = round((s * 5.0 + 4.0 * min(unten, 1.2)) * h);
	vec2 q = vec2(mod(t.x - round(biegung * h * h), g.x), t.y - runter);
	COLOR = q.y < 0.0 ? vec4(0.0) : ton * texture(TEXTURE, (q + 0.5) / g);
}
