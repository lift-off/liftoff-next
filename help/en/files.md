# Models and files

A model is a file that ends in .liftoff. It holds all variants and all airfoils that the model needs.

The files are where you save them. You can copy them, send them and keep them in a folder of your cloud. When Liftoff is installed, a double click opens the model.

<a id="folders"></a>
## Folders

In the settings under "Storage" you choose:

- **Models:** the folder where Liftoff starts when you open a model or save it for the first time.
- **Your airfoils:** the place for airfoils that you import. Liftoff makes a folder "Liftoff airfoils" there and copies your airfoils to it. The old folder stays as it is.

If both folders are in your cloud, you have everything on several computers. New airfoils from another computer appear after the next start.

<a id="save"></a>
## Save

- You always work on one model. When you go back to "Models", it stays open with all changes. When you close it or quit, Liftoff asks whether you want to save.
- "Recently opened" lists your last ten models. If one is missing, its file was moved or deleted. Then use "Open…".
- A dot next to the name means there are unsaved changes.
- Samples always stay as they are. Saving creates a model of your own.
- If another program changed the file in the meantime, Liftoff asks before it overwrites it.

<a id="old-models"></a>
## Import old models

"Import old models…" opens .mdl files of the old Liftoff. The old file stays as it is, you get a new model.

If something in the old file is incomplete or contradicts itself, you see a note above the drawing. Check the shape then. If an airfoil is missing, see [Missing airfoils](airfoils.md#missing).

The results can differ from the old Liftoff, because several old errors are fixed. See [How Liftoff calculates](calculation.md#differences).

<a id="variants"></a>
## Variants

A variant is one design of the same model, for example with another airfoil. You switch between them on the left, below the name. The [report](reports.md) "Comparison of variants" shows them side by side.

The button "…" next to them opens "Model and variants". Here you can:

- add a new variant or copy an existing one
- rename and delete variants
- describe the model and each variant

"Cancel" leaves everything as it was. The changes reach the file only when you save.

<a id="send"></a>
## Send and delete

- "Send by E-Mail…" in the menu "File" opens a new e-mail and shows you the file. Drag it into the e-mail. Whoever gets it only needs Liftoff, because the airfoils are included.
- "Delete Model…" closes the model and moves its file to the trash. You can get it back from there until you empty it. An old .mdl file that the model came from stays.

<a id="wing-designer"></a>
## Wing Designer

Liftoff reads and writes files of the STEP-FOUR Wing Designer (.s4w). You find this in the menu "File" under "Wing Designer", for the wing and for the horizontal tail.

- **Import:** replaces the shape in the open variant. The spar width and the distance of the tail are not in the file and stay as they are. If Liftoff does not know an airfoil, the present one stays. "Undo" brings the old shape back.
- **Export:** writes chords, thicknesses, sweep and the names of the airfoils. Wing Designer needs the coordinates of the airfoils as files of their own. You export them on the page [Airfoils](airfoils.md#edit).
