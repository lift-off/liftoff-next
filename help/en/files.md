# Models and files

A model is a file that ends in .liftoff. It holds all variants and all airfoils that the model needs.

The files are where you save them. You can copy them, send them and keep them in a folder of your cloud.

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
