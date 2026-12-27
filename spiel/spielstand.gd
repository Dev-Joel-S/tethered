extends Node
## Was über Gebiete hinweg gilt. Wird nicht gespeichert, der Abschnitt ist kurz.

## So lange dauert die Heilung in Sekunden Spielzeit.
const HEILZEIT := 180.0

## Ist der Faden des Helden gerissen? Erst dann sieht er die Fäden der anderen.
var frei := false
## 1 = frisch verletzt, 0 = vollständig geheilt.
var verletzung := 0.0
## Zuletzt gesagte Sätze, damit sich niemand direkt wiederholt.
var letzte_saetze: Dictionary = {}


func neu_beginnen() -> void:
	frei = false
	verletzung = 0.0
	letzte_saetze.clear()


func verletzen() -> void:
	verletzung = 1.0


func heilen(delta: float) -> void:
	if verletzung > 0.0:
		verletzung = maxf(0.0, verletzung - delta / HEILZEIT)
