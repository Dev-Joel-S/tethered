shader_type canvas_item;
// Eine weiche Nebelschwade in beliebiger Größe, gerastert im Spielpixel statt im Bild.

uniform sampler2D rauschen : repeat_enable, filter_linear;

varying vec4 ton;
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
	ton = COLOR;
	welt = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
	float mitte = clamp(1.0 - length(UV - 0.5) * 2.0, 0.0, 1.0);
	float n = texture(rauschen, welt / vec2(420.0, 150.0) + vec2(TIME * 0.006, 0.0)).r;
	float a = pow(mitte, 1.6) * mix(0.7, 1.15, n);
	a = floor(clamp(a, 0.0, 1.0) * 14.0 + bayer(floor(welt))) / 14.0;
	COLOR = vec4(ton.rgb, ton.a * a);
}
