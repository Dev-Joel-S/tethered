shader_type canvas_item;
// Pixelbilder in jeder Größe ohne Flimmern: Vergrößert bleiben die Pixel scharf, nur ihre Ränder werden
// geglättet. Verkleinert wird weich gemittelt. Braucht am Knoten einen linearen Texturfilter.

varying vec4 ton;

void vertex() {
	ton = COLOR;
}

void fragment() {
	vec2 groesse = vec2(textureSize(TEXTURE, 0));
	vec2 p = UV * groesse;
	vec2 breit = max(fwidth(p), vec2(0.0001));
	vec2 rest = fract(p);
	vec2 glatt = clamp(rest / breit, 0.0, 0.5) + clamp((rest - 1.0) / breit + 0.5, 0.0, 0.5);
	vec2 q = mix((floor(p) + glatt) / groesse, UV, step(vec2(1.0), breit));
	COLOR = textureGrad(TEXTURE, q, dFdx(UV), dFdy(UV)) * ton;
}
