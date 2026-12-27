extends Cutscene
## Der Sturz. Danach ist der Held frei und verletzt.


func _vorbei() -> void:
	Spielstand.frei = true
	Spielstand.verletzen()
