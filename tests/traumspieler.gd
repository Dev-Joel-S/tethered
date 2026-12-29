class_name Traumspieler
extends RefCounted
## Spielt die Träume so, wie sie gemeint sind. Der Bot und die Prüfungen benutzen ihn.

const TASTEN := ["links", "rechts", "hochziehen", "ducken"]

var _zeit := 0.0
var _schritt := 0


## Einen Schritt weiter. tasten ist, was der Bot sonst zum Drücken benutzt: tasten.call(name, an).
func spiele(traum: Node2D, delta: float, tasten: Callable) -> void:
	_zeit += delta
	var s: PackedFloat32Array = traum.call("stand")
	var an := {}
	match String(traum.get("welcher")):
		"schirme":
			if s[5] == 0.0:
				if absf(s[3]) > 0.35:
					an["rechts" if s[3] > 0.0 else "links"] = true
				if absf(s[4]) > 0.35:
					an["ducken" if s[4] > 0.0 else "hochziehen"] = true
		"bahn":
			# Näher heran, aber nur so weit, wie sie es schon zulässt.
			if s[0] > maxf(30.0, s[5] + 11.0):
				an["links"] = true
		"band":
			_nach(an, s[1] - s[0], 7.0)
			if s[2] > 0.0 and an.is_empty() and fmod(_zeit, 0.4) < 0.1:
				an["hochziehen"] = true
		"nummer":
			# Erst klopft er am Schalter, dann rüttelt er an der Tür, dann wirft er sie weg.
			var ziele := [324.0, 419.0, 232.0, 419.0]
			var ziel: float = ziele[mini(_schritt, 3)]
			_nach(an, ziel - s[0], 8.0)
			if an.is_empty() and s[4] == 0.0 and fmod(_zeit, 0.4) < 0.1:
				an["hochziehen"] = true
			if [s[5] > 0.0, s[6] > 0.0, s[3] > 0.0, false][mini(_schritt, 3)]:
				_schritt += 1
		"treppe":
			# Drei Stockwerke lang hinauf, dann bleibt er stehen.
			if s[3] == 0.0 and s[1] < 3.0 and s[2] == 0.0:
				an["rechts" if s[5] > 0.0 else "links"] = true
		"koffer":
			# Fünf Dinge will er mitnehmen, zugehen tut er erst mit dreien.
			if s[7] == 0.0 and s[8] == 0.0:
				var voll := s[1] >= 0.0
				var ziel := 318.0
				if s[5] > 0.0:
					ziel = 460.0
				elif not voll and s[6] == 0.0 and s[3] < 5.0:
					ziel = s[2]
				_nach(an, ziel - s[0], 5.0)
				if an.is_empty() and fmod(_zeit, 0.5) < 0.1:
					an["hochziehen"] = true
		"zimmer":
			if s[2] > 0.0:
				_nach(an, s[1] - s[0], 6.0)
				if an.is_empty() and fmod(_zeit, 0.5) < 0.1:
					an["hochziehen"] = true
	for t: String in TASTEN:
		tasten.call(t, an.has(t))


func _nach(an: Dictionary, weg: float, genau: float) -> void:
	if absf(weg) > genau:
		an["rechts" if weg > 0.0 else "links"] = true
