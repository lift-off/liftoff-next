# Models and files

A model is a file that ends in .liftoff. It holds all variants and all airfoils that the model needs.

The files are where you save them. You can copy them, send them and keep them in a folder of your cloud. When Liftoff is installed, a double click opens the model.

<a id="folders"></a>
## Folders

In the settings under "Storage" you choose:

- **Models:** the folder where Liftoff starts when you open a model or save it for the first time.
- **Your airfoils:** the place for airfoils that you import. Liftoff makes a folder "Liftoff airfoils" there and copies your airfoils to it. The old folder stays as it is.

If both folders are in your cloud, you have everything on several computers. If another device changes a model that you have open without unsaved changes, Liftoff shows the new version by itself. New airfoils appear by themselves too.

**iPhone and iPad:** If you use Liftoff there with iCloud Drive, choose "Share Storage" on the Mac. Then all devices have the same state. Your present models stay in the old folder. Drag them over in the Finder if you want them everywhere.

<a id="save"></a>
## Save

- You always work on one model. When you go back to "Models", it stays open with all changes. When you close it or quit, Liftoff asks whether you want to save.
- "Models" shows all models in your folder for models, the last used ones first. Models from other folders that you opened recently are there too. To open others, use "Open from File…" in the menu "File".
- You change the name of the model at the top left. The next time you save, the file gets this name too, unless another file there already has it.
- A dot next to the name means there are unsaved changes.
- Samples always stay as they are. Saving creates a model of your own.
- If another program changed the file in the meantime, Liftoff asks before it overwrites it.

<a id="old-models"></a>
## Import old models

"Bring Over Models from the Old Liftoff…" in the menu "File" brings over models and your own airfoils from the old Liftoff. On Windows, Liftoff finds them itself. On another computer, you choose a folder with copies of the old files.

Liftoff only copies. The old files stay as they are, and you can keep using the old Liftoff. Samples and included airfoils stay there. If you changed an included airfoil, it comes as your "own version", and your models use it.

To open a single .mdl file, use "Open from File…" in the menu "File".

If something in the old file is incomplete or contradicts itself, you see a note above the drawing. Check the shape then. If an airfoil is missing, see [Missing airfoils](airfoils.md#missing).

The results can differ from the old Liftoff, because several old errors are fixed. See [How Liftoff calculates](calculation.md#differences).

<a id="variants"></a>
## Variants

A variant is one design of the same model, for example with another airfoil. You switch between them on the left, below the name. The [comparison](files.md#compare) shows them side by side.

The button "…" next to them opens "Model and variants". Here you can:

- add a new variant or copy an existing one
- rename and delete variants
- describe the model and each variant

"Cancel" leaves everything as it was. The changes reach the file only when you save.

<a id="compare"></a>
## Compare variants

"Compare" in the sidebar shows the variants of the model side by side: one column per variant, with your inputs and the calculated values.

- At the top you choose which variants to compare.
- "Hide identical values" leaves only the rows that differ. The values count as the table shows them, so rounded.
- Differences are colored. A dash means that this variant does not have the value.

Liftoff compares the panel breaks in their order, starting at the root.

<a id="send"></a>
## Rename, copy, send and delete

- Under "Models", each card has a button "…". It renames, copies or deletes a model. A right click on the card works too. The copy is in the same folder.
- "Send by E-Mail…" in the menu "File" opens a new e-mail and shows you the file. Drag it into the e-mail. Whoever gets it only needs Liftoff, because the airfoils are included.
- The menu "File" can delete the open model too. Liftoff closes the model and moves its file to the trash. An old .mdl file that the model came from stays.

<a id="restore"></a>
## Bring back what you deleted

After you delete something, a message with "Undo" appears at the bottom. It brings back the model or your own airfoil as it was last saved. If there is another model with this name by now, the restored one gets a number.

Later you can use the trash, until you empty it:

- **Model:** Drag the file from the trash to your folder for models. "My models" shows where it is. Then open the page "Models" again.
- **Your own airfoil:** Drag the file to the folder for your airfoils. The settings show it under "Storage". Then start Liftoff again.

On a Mac, the entry "Put Back" is often missing in the trash. Dragging works all the same.

<a id="wing-designer"></a>
## Wing Designer

Liftoff reads and writes files of the STEP-FOUR Wing Designer (.s4w). You find this in the menu "File" under "Wing Designer", for the wing and for the horizontal tail.

- **Import:** replaces the shape in the open variant. The spar width and the distance of the tail are not in the file and stay as they are. If Liftoff does not know an airfoil, the present one stays. "Undo" brings the old shape back.
- **Export:** writes chords, thicknesses, sweep and the names of the airfoils. Wing Designer needs the coordinates of the airfoils as files of their own. You export them on the page [Airfoils](airfoils.md#edit).
