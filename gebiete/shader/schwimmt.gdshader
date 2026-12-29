shader_type canvas_item;
// Ein Tier im Wasser, das näher am Betrachter oder weiter weg schwimmt als die Hauptperson. Es hat seine eigene
// Wasserlinie: Darüber sieht man es, darunter spiegelt es sich, und um den Panzer laufen kurze helle Wellen.

// So hoch steht hier das Wasser (Welt), und hier ist der Grund.
uniform float linie = 200.0;
uniform float grund = 240.0;
// 0: Es ist in seinem eigenen Streifen, das Wasser davor malt ein anderer Knoten.
uniform float eigen = 0.0;
uniform vec4 wasser : source_color = vec4(0.42, 0.60, 0.58, 1.0);
// Weiter weg ist mehr Nebel dazwischen.
uniform vec4 dunst : source_color = vec4(0.62, 0.79, 0.71, 1.0);
uniform float dunstig = 0.0;
// Näher am Betrachter ist es etwas dunkler, sonst verschwimmt Panzer mit Panzer.
uniform float hell = 1.0;
// Wie weit es aus dem Wasser schaut, 0 bis 1.
uniform float oben = 1.0;

varying vec2 welt;
varying vec2 hier;
varying vec4 ton;

void vertex() {
	ton = COLOR;
	welt = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
	hier = VERTEX;
}

void fragment() {
	float d = floor(welt.y) - linie;
	vec4 f = texture(TEXTURE, UV);
	f.rgb = mix(f.rgb * hell, dunst.rgb, dunstig);
	if (eigen > 0.5 && d >= 0.0) {
		float w = floor(sin(d * 1.3 - TIME * 2.1 + sin(hier.x * 0.05) * 1.4) * (0.6 + d * 0.07) + 0.5);
		vec4 s = texture(TEXTURE, UV + vec2(w, -2.0 * d - 1.0) * TEXTURE_PIXEL_SIZE);
		f = vec4(mix(mix(s.rgb * hell, dunst.rgb, dunstig), wasser.rgb, 0.42), s.a * 0.72 * (1.0 - d / 24.0) * step(d, 23.0));
		// Kurze Striche links und rechts vom Panzer, sie laufen nach außen weg.
		float weg = abs(hier.x) - 40.0 - d * 2.0;
		float strich = step(0.55, sin(abs(hier.x) * 0.42 - TIME * 3.0 + d * 1.9)) * step(mod(d, 3.0), 0.5) * step(d, 7.0);
		float rand = step(0.0, weg) * step(weg, 16.0) * strich * oben;
		f = mix(f, vec4(mix(wasser.rgb, vec3(0.86, 0.95, 0.9), 0.3), 0.6), rand);
	}
	if (welt.y > grund) {
		f.a = 0.0;
	}
	COLOR = f * ton;
}
