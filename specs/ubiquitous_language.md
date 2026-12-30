# Ubiquitous language

> **Kurzfassung (Deutsch):** Jeder Fachbegriff hat genau einen deutschen und einen englischen Namen. Diese Namen gelten im Code, in den Dateien, im UI, in der Doku und in den Reports. Die Beta verwendet diese Begriffe schon. Bestätigt sind sie noch nicht, Hinweise von Modellbauern sind willkommen.

Status: 27 December 2026. The rule "one term, one name" is decided. The terms below are **proposed**.

The column "Meaning" is in German on purpose, so that German-speaking model builders can check it.

## Rules

- One term, one name. Synonyms appear only in the column "Meaning".
- Code and files use the English name, written out. No short forms such as `K1` or `LM`.
- The unit is part of the name: `chordMm`, `maxSpeedMPerS`. Lengths are always in millimeters.
- The table shows names as they appear in files. In code, keep the word and use the case style of the language, for example `chord_mm` in Rust.
- The UI shows the German or English term with its common short form (EWD, Ca, t/4).
- Coefficients: Ca, Cw, Cm in German, CL, CD, CM in English.

## Glossary

"Old name" is the name in the Delphi code or in the old files.

### Model

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Modell | model | `Model` | Ein Flugmodell mit einer oder mehreren Varianten | modell |
| Variante | variant | `Variant` | Eine Auslegung des Modells, z.B. mit anderem Profil | variante, im UI «Version» |
| Bereich | page area | `PageArea` | Gruppe von Ansichten eines Modells, auf dem iPhone ein Tab, in der Seitenleiste eine Überschrift: Entwurf (draft), Flug (flight), Bau (building, im UI «Build»), Ausgabe (output) | – |
| Rechenmodus | calculation mode | `CalculationMode` | «Neu» (modern) oder «Klassisch Liftoff, inkl. Fehler» (classic) | neu |
| Auslegung | design calculation | `designModel` | Rechnet Schwerpunkt, Leitwerke und Leistung aus den Eingaben | AuslegungBerechnen |
| Schnelle Auslegung, im UI «Auslegung» | quick design | `QuickDesign` | Erste Ansicht eines Modells. Wenige Eingaben ergeben ein grobes Modell | Basisdaten |
| Vorschlag | suggestion | `Suggestions` | Wert, den der Nutzer noch nicht festgelegt hat. Er folgt den anderen Eingaben und steht nicht in der Datei | fehlt |
| Ablage | storage | `Storage` | Ordner mit den Modellen und eigenen Profilen des Nutzers, auf dem Gerät oder in seiner Cloud | fehlt |

### Wing and geometry

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Tragflügel | wing | `Wing` | Beide Hälften zusammen, auch «Tragfläche» | Flaeche |
| Schnitt | section | `Section` | Stelle am Flügel mit Tiefe, Pfeilung und Profil. Wurzel, Knick und Randbogen sind Schnitte | fehlt |
| Flügelwurzel | wing root | `root` | Innerster Schnitt, auf der Mittellinie des Rumpfs | Wurzel… |
| Knick | panel break | `panelBreak` | Schnitt zwischen Wurzel und Randbogen, auch «Trapezstoss» | Knick, Trapezstoss |
| Randbogen | wing tip | `tip` | Äusserster Schnitt | Randbogen, Aussen… |
| Trapez | panel | `Panel` | Flügelstück zwischen zwei Schnitten | Trapez, Segment |
| Abstand von der Mitte | spanwise position | `positionMm` | Von der Mittellinie bis zum Schnitt | Abstand, LageTrapezstoss |
| Spannweite | wingspan | `wingspanMm` | Randbogen zu Randbogen | Spannweite, B |
| Flügeltiefe | chord | `chordMm` | Nase bis Endkante eines Schnitts | Fluegeltiefe, T |
| Nase, Vorderkante | leading edge | `leadingEdge` | Vorderster Punkt eines Schnitts | Nase |
| Endkante | trailing edge | `trailingEdge` | Hinterster Punkt eines Schnitts | Endkante |
| Pfeilung | sweep offset | `sweepOffsetMm` | Nase des Schnitts gegenüber der Nase der Wurzel. Nach hinten positiv, nach vorn negativ. Kein Winkel | Pfeilung, PF |
| t/4-Linie | quarter-chord line | `quarterChordLine` | Verbindet die Punkte bei einem Viertel der Tiefe | t/4 |
| Flügelfläche | wing area | `areaDm2` | Grundriss beider Hälften | F, FLW |
| Streckung | aspect ratio | `aspectRatio` | Spannweite im Quadrat durch Fläche | L1, LA |
| Effektive Zuspitzung | effective taper ratio | `effectiveTaperRatio` | Zuspitzung eines einfachen Trapezes mit gleicher Fläche | Z |
| Mittlere Tiefe | mean chord | `meanChordMm` | Fläche durch Spannweite | T4 |
| Bezugsflügeltiefe | mean aerodynamic chord (MAC) | `meanAerodynamicChordMm` | Aerodynamisches Mittel der Tiefe | LM |
| Tiefe am Flächenhalbierer (TmF) | area-bisecting chord | `areaBisectingChordMm` | Tiefe dort, wo innen und aussen gleich viel Fläche liegt | TMF, «mittlere Tiefe geometrisch» |

### Tail

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Höhenleitwerk (HLW) | horizontal tail | `HorizontalTail` | Flosse und Ruder zusammen | Hlw, englisch «Elevator» |
| Seitenleitwerk (SLW) | vertical tail | `VerticalTail` | Flosse und Ruder zusammen | FS, englisch «Fin» |
| V-Leitwerk | V-tail | `VTail` | Zwei schräge Hälften ersetzen Höhen- und Seitenleitwerk. Masse und Fläche gelten entlang der Hälften, also in wahrer Grösse | – |
| Öffnungswinkel | opening angle | `vTailOpeningAngleDegrees` | Winkel zwischen den beiden Hälften des V-Leitwerks, von hinten gesehen | – |
| Wirkt als Höhenleitwerk, wirkt als Seitenleitwerk | horizontal area, vertical area (of a V-tail) | `horizontalAreaDm2`, `verticalAreaDm2` | Teile der wahren Fläche eines V-Leitwerks, die ein Höhen- und ein Seitenleitwerk ersetzen | – |
| Leitwerkshebelarm | tail arm | `tailArmMm` | Hebel des Höhenleitwerks. In der Neutralpunktrechnung von t/4-Punkt zu t/4-Punkt | Leitwerkshebel, RH (in dm), RL |
| Abstand Flügel zu HLW | wing-to-tail distance | `distanceFromWingMm` | Nase der Flügelwurzel bis Nase der HLW-Wurzel | AbstandFluegelHlw |
| HLW-Volumenbeiwert | horizontal tail volume coefficient | `horizontalTailVolumeCoefficient` | HLW-Fläche mal Hebelarm, durch Flügelfläche mal Tiefe | STFH, «Längsstabilität nach Thies» |
| Seitenstabilitätsfaktor nach Thies | Thies yaw stability factor | `thiesYawStabilityFactor` | Flügelfläche mal halbe Spannweite, durch SLW-Fläche mal Hebelarm | STFS |

### Center of gravity and stability

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Schwerpunkt (SP) | center of gravity (CG) | `centerOfGravityMm` | Abstand hinter der Nase der Flügelwurzel | SP, DP |
| Druckpunkt | center of pressure | `centerOfPressureMm` | Angriffspunkt des Auftriebs, wandert mit Ca | DP, D |
| Neutralpunkt | neutral point | `neutralPointMm` | Hier ändert sich das Moment nicht mit dem Anstellwinkel | NP, XNPerseke, XNAlth, XNSchenk |
| Neutralpunkt des Flügels | wing aerodynamic center | `wingAerodynamicCenterMm` | Nur der Flügel, ohne Leitwerk | XN |
| Stabilitätsmass | static margin | `staticMarginPercent` | Abstand Schwerpunkt zu Neutralpunkt, in Prozent der Tiefe | Stabilitaetsmass |
| Empfohlenes Stabilitätsmass | recommended static margin | `recommendedStaticMarginPercent` | Aus dem Nullmomentbeiwert gerechnet, nach Perseke | NPNeu |
| Stufen des Schwerpunkts | center of gravity levels | `safeMm`, `glideMm`, `speedMm` | Sicher, Gleitflug, Schnellflug | Stab1, Stab2, Stab3 |
| Neutralpunktrücklage | static margin distance | `staticMarginMm` | Derselbe Abstand in mm | NE |
| Einstellwinkeldifferenz (EWD) | decalage | `decalageDegrees` | Winkel zwischen Flügel und Höhenleitwerk | EWD |
| Nullauftriebswinkel | zero-lift angle | `zeroLiftAngleDegrees` | Anstellwinkel ohne Auftrieb | Alpha0 |
| Nullmomentbeiwert | zero-lift moment coefficient | `zeroLiftMomentCoefficient` | Nickmoment des Profils ohne Auftrieb | cm0 |

### Performance

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Auftriebsbeiwert Ca | lift coefficient CL | `liftCoefficient` | Beim einzelnen Profil klein geschrieben: ca, cl | ca, C |
| Auslegungs-Ca | design lift coefficient | `design.liftCoefficient` | Ca, für das der Schwerpunkt gerechnet wird | Schwerpunkt (!) |
| Widerstandsbeiwert Cw | drag coefficient CD | `dragCoefficient` | Total für das ganze Modell | cwges |
| Profilwiderstand | profile drag | `profileDragCoefficient` | Anteil aus den Polaren | cwp |
| Induzierter Widerstand | induced drag | `inducedDragCoefficient` | Anteil durch den Auftrieb | cwi |
| Rumpf- und Interferenzwiderstand | fuselage and interference drag | `fuselageDragCoefficient` | Pauschale nach Torunski | cw |
| Fluggewicht | flying weight | `massG` | Masse in Gramm | G |
| Flächenbelastung | wing loading | `wingLoadingGPerDm2` | Masse pro Flügelfläche | Flaechenbelastung |
| Gewicht ohne Flügel | mass without wing | `massWithoutWingG` | Rumpf, Leitwerk, Akku und Technik. Daraus schlägt Liftoff die Flächenbelastung vor | G |
| Übliche Flügelmasse | usual wing mass | `usualWingMassG` | Faustregel des alten Liftoff aus Spannweite und Streckung | GFF |
| Flächenbelastung nach FAI | FAI wing loading | `faiWingLoadingGPerDm2` | Masse pro Flügel- und HLW-Fläche | FAI |
| Gleitzahl | glide ratio | `glideRatio` | Strecke durch Höhenverlust | E |
| Sinkgeschwindigkeit | sink rate | `sinkRateMPerS` | Höhenverlust pro Sekunde | Vs |
| Leistungskennzahl | performance index | `performanceIndex` | Vergleicht Modelle verschiedener Grösse. Für Allround, Thermik und Strecke | LKZ, LKZTH, LKZSTR |
| Gleitpolare, Sinkpolare | glide polar, sink polar | `glidePolar`, `sinkPolar` | Kurven über der Fluggeschwindigkeit | Leistungsdaten |

### Test flight

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Probeflug | test flight | `TestFlight` | Gerechneter Flug des offenen Modells in der senkrechten Ebene, ohne Steuern | fehlt |
| Startart | start mode | `Start` | «Gleiten» oder «Anstechen» | fehlt |
| Anstechen | nose-down start | `NoseDown` | Start mit der Nase 20 Grad nach unten. Zeigt, ob sich das Modell fängt | fehlt |
| Urteil | verdict | `Verdict` | Ein Satz zum Flug, zum Beispiel «Gleitet ruhig» | fehlt |
| Gleichgewicht | trim | `Trim` | Der ruhige Gleitflug, in dem kein Moment übrig bleibt | fehlt |
| Passende EWD | fitting decalage | `fittingDecalage` | Mit ihr gleitet das Modell beim Auslegungs-Ca | fehlt |
| Übernommener Schwerpunkt, übernommene EWD | adopted center of gravity, adopted decalage | `design.centerOfGravityMm`, `design.decalageDegrees` | Vom Nutzer aus dem Probeflug ins Modell übernommen. Die drei Stufen bleiben Vorschläge | fehlt |
| Beiwerttabelle | coefficient table | `CoefficientTable` | Ca und cw eines Profils über Anstellwinkel und Re-Zahl, auch nach dem Strömungsabriss | fehlt |
| Strömungsabriss | stall | `isStalled` | Der Anstellwinkel ist grösser als beim höchsten Auftrieb | fehlt |
| Abwind | downwash | `downwash` | Der Flügel lenkt die Luft nach unten, das ändert den Anstellwinkel am Leitwerk | fehlt |
| Bodenkontakt, Absturz | ground contact, crash | `GroundContact`, `isCrash` | Absturz heisst: hart oder steil in den Boden | fehlt |

### Assistants

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Assistent | assistant | `Assistant` | KI-Programm, das Liftoff als Werkzeug benutzt, z.B. Claude | fehlt |
| Verbindung | connection | `Connection` | Eintrag beim Assistenten, damit er Liftoff findet | fehlt |
| Skill «Modelle auslegen» | skill "Design models" | `Skill` | Anleitung für Assistenten, wie man ein Modell auslegt | fehlt |

### Airfoil

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Profil | airfoil | `Airfoil` | Querschnitt des Flügels. In britischem Englisch «aerofoil» | Profil |
| Profilkoordinaten | airfoil coordinates | `coordinates` | Punkte der Kontur als Anteil der Tiefe | Koordinaten |
| Unklare Kontur | unclear outline | `outlineUnclear` | Die Kontur ist wahrscheinlich beschädigt, jemand muss sie prüfen | fehlt |
| Profilbibliothek | airfoil library | `AirfoilLibrary` | Alle Profile, die der Nutzer wählen kann: mitgelieferte und eigene | Profildatenbank |
| Eigenes Profil | own airfoil | `OwnAirfoil` | Vom Nutzer angelegt, importiert oder geändert | fehlt |
| Eigene Version | own version | `Renamed` | Kopie eines mitgelieferten Profils, das der Nutzer im alten Liftoff geändert hat, z.B. «RG 15 (eigene Version)» | fehlt |
| Profildicke | airfoil thickness | `thicknessPercent` | Grösste Dicke in Prozent der Tiefe | Profildicke, PH |
| Wölbung | camber | `camberPercent` | Grösste Höhe der Mittellinie über der Sehne, in Prozent der Tiefe | fehlt |
| Profilpolare | airfoil polar | `Polar` | Ca und Cw bei einer Re-Zahl | TRESet |
| Re-Zahl | Reynolds number | `reynolds` | Kennzahl aus Tempo und Tiefe | Rei, Rem, Rea |
| Windkanal | airfoil analysis | `AirfoilAnalysis` | Rechnet Polaren aus Koordinaten | extern (Profili, XFOIL) |
| Anstellwinkel | angle of attack | `angleOfAttackDegrees` | Winkel zwischen Anströmung und Profilsehne | Alpha |
| Momentenbeiwert Cm | moment coefficient CM | `momentCoefficient` | Nickmoment um t/4, Nase hoch positiv | cm |
| Umschlagpunkt | transition | `transitionUpper`, `transitionLower` | Hier wird die Strömung turbulent, als Anteil der Tiefe | fehlt |
| Turbulator | forced transition | `forcedTransitionUpper`, `forcedTransitionLower` | Stelle, an der ein Zackenband o.ä. den Umschlag erzwingt | fehlt |
| Ncrit | critical amplification factor | `criticalAmplification` | Wie ruhig die Luft ist. 9 ist üblich, höher ist ruhiger | fehlt |
| Vertrauenswert | confidence | `confidence` | Von 0 bis 1. Wie verlässlich der Windkanal rechnet, keine Fehlerangabe | fehlt |

### Spar and wing joiner

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Holm | spar | `Spar` | Trägt die Biegung des Flügels | Holm, englisch «Spare» |
| Holmgurt | spar cap | `sparCap` | Nimmt Zug und Druck auf | Holmgurt |
| Holmsteg | shear web | `shearWeb` | Verbindet die Gurte, nimmt den Schub auf | Steg |
| Kern | core | `core` | Füllung zwischen den Stegen | Kernmaterial |
| Roving | roving | `rovingCount` | Kohlefaserstrang im Gurt | AnzahlRovings |
| Zuschnitt | rovings to cut | `RovingCut` | Rovings mit gleicher Länge für einen Gurt einer Flügelhälfte | fehlt |
| Holm bauen | build the spar | `sparBuild` | Beim Bauen abhaken, welche Rovings im Holm liegen | fehlt |
| Eingelegt | laid | `laid` | Der Roving liegt im Gurt | fehlt |
| Biegemoment | bending moment | `bendingMomentNmm` | Belastung an der Stelle x | Mb |
| Querkraft | shear force | `shearForceN` | Belastung an der Stelle x | Q |
| Widerstandsmoment | section modulus | `sectionModulusMm3` | Wie gut der Querschnitt einer Biegung standhält | Wb, englisch «Drag moment» |
| Steckung | wing joiner | `WingJoiner` | Stab, der die Flügelteile verbindet, rund oder rechteckig | Steckverbindung |

### Plan

| German | English | In code | Meaning (German) | Old name |
|---|---|---|---|---|
| Plan im Massstab | plan to scale | `scalePlan` | Verkleinerte Übersicht auf einem A4-Blatt, mit allen Massen | fehlt |
| Bauplan 1:1 | plan in full size | `full_size_plan` | Rechte Hälfte in echter Grösse, zum Bauen | fehlt |
| Profilschablone | airfoil template | `airfoilTemplate` | Umriss einer Rippe in echter Grösse, zum Ausschneiden | fehlt |
| Rippe | rib | `rib` | Querschnitt des Flügels ohne die Beplankung | fehlt |
| Beplankung | sheeting | `sheetingMm` | Haut des Flügels, z.B. aus Balsa. Um ihre Dicke ist die Rippe ringsum kleiner als das Profil | fehlt |

## Traps

- **TmF is not the mean aerodynamic chord.** For the Quasar E it is 233 mm against 223 mm. The old code uses TmF for the design and the mean aerodynamic chord for the neutral point.
- **`Schwerpunkt` in old files is a lift coefficient**, not a position.
- **`Leitwerkshebel` in old files is in decimeters.**
- **`Pfeilung` is a distance in mm**, not an angle.

## Wrong translations in the old Liftoff

| Old | Problem | Use |
|---|---|---|
| Tail bellcrank | A bellcrank is a lever that redirects a control rod | tail arm |
| Elevator | Only the moving part | horizontal tail |
| Drag moment | Sounds like air resistance | section modulus |
| Spare | A replacement part | spar |
| Position of centerline | Means the panel break | panel break position |
| Mean geometric chord (for TmF) | Is the name of another value | area-bisecting chord |

## Open

- Is "TmF" common among model builders, or is there a better German name?
- "Knick" or "Trapezstoss"? Proposed: Knick.
