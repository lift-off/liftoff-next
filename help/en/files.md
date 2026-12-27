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

A variant is one design of the same model, for example with another airfoil. You switch between them on the left, below the name. The [report](reports.md) "Comparison of variants" shows them side by side.
