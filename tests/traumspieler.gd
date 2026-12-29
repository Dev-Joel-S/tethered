class_name Traumspieler
extends RefCounted
## Spielt die Träume so, wie sie gemeint sind. Der Bot und die Prüfungen benutzen ihn.

const TASTEN := ["links", "rechts", "hochziehen", "ducken"]

var _zeit := 0.0
var _halten := 0.0
var _was := ""
var _stoss := 0


## Einen Schritt weiter. tasten ist, was der Bot sonst zum Drücken benutzt: tasten.call(name, an).
func spiele(traum: Node2D, delta: float, tasten: Callable) -> void:
	_zeit += delta
	_halten -= delta
	var s: PackedFloat32Array = traum.call("stand")
	var an := {}
	match String(traum.get("name")):
		"falter":
			if s[3] == 0.0:
				_nach(an, s[4] - s[1], 5.0)
				# Kurz antippen, sooft er zu tief ist.
				if s[2] > s[5] - 3.0 and fmod(_zeit, 0.36) < 0.1:
					an["hochziehen"] = true
		"stachel":
			if s[0] > 47.0:
				an["links"] = true
			elif s[0] < 34.0:
				an["rechts"] = true
		"stein":
			var oben := s[1] > 374.0
			if s[4] == 1.0 and s[0] < 3.0:
				an["rechts" if s[1] < s[2] - 18.0 or (s[1] < s[2] and s[2] < 400.0) else "links"] = true
			elif not oben:
				an["rechts"] = true
		"flur":
			if s[1] < 5.5:
				an["rechts"] = true
		"boot":
			if s[2] > 0.0:
				_nach(an, s[2] - s[1], 9.0)
				if absf(s[2] - s[1]) < 12.0 and fmod(_zeit, 0.5) < 0.1:
					an["hochziehen"] = true
			elif s[3] > 1.0:
				an["links"] = true
		"baer":
			if s[2] < 226.0 and _halten < 0.0:
				an["rechts"] = true
			elif s[0] + s[1] < 6.0:
				if _halten < -0.7:
					_stoss += 1
					_was = "hochziehen" if _stoss % 2 == 0 else "ducken"
					_halten = 0.3 if _stoss % 3 != 0 else 0.05
				if _halten > 0.0:
					an[_was] = true
	for t: String in TASTEN:
		tasten.call(t, an.has(t))


func _nach(an: Dictionary, weg: float, genau: float) -> void:
	if absf(weg) > genau:
		an["rechts" if weg > 0.0 else "links"] = true
