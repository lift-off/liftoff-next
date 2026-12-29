# Models and files

A model is a file that ends in .liftoff. It holds all variants and all airfoils that the model needs. Liftoff on the Mac, on Windows and on Linux opens the same files.

## Folders

Your models are in the app "Files", on the device or in iCloud Drive. If they are in iCloud Drive, you have them on all your devices.

Airfoils that you import or draw stay on this device. But a model always holds the airfoils that it uses.

## Save

- Liftoff saves every change by itself.
- To change the name of the model, use the small arrow next to the name at the top. The file always has the same name as the model.
- Samples always stay as they are. Opening one creates a model of your own.

## Import old models

First copy the files of the old Liftoff to the app "Files", for example to iCloud Drive. Then tap "Bring Over Old Models…" in the menu "…" on the first screen and choose the folder. This brings over models and your own airfoils together.

Liftoff only copies. The old files stay as they are, and you can keep using the old Liftoff. Samples and included airfoils stay there. If you changed an included airfoil, it comes as your "own version", and your models use it.

For a single .mdl file, begin a new model and tap "Start from a Sample or an Old Model…".

If something in the old file is incomplete or contradicts itself, Liftoff shows a note. Check the shape then. If an airfoil is missing, see [Missing airfoils](airfoils.md#missing).

The results can differ from the old Liftoff, because several old errors are fixed. See [How Liftoff calculates](calculation.md#differences).

## Variants

A variant is one design of the same model, for example with another airfoil. You switch between them in the menu "…" at the top right. The [comparison](files.md#compare) shows them side by side.

The same menu opens "Model and Variants". Here you can:

- add a new variant or copy an existing one
- rename and delete variants
- describe the model and each variant

## Compare variants

"Compare" in the blue bar shows the variants of the model side by side: one column per variant, with your inputs and the calculated values.

- At the top you choose which variants to compare.
- "Hide identical values" leaves only the rows that differ. The values count as the table shows them, so rounded.
- Differences are colored. A dash means that this variant does not have the value.

Liftoff compares the panel breaks in their order, starting at the root.

## Rename, copy, send and delete

Hold your finger on a model on the first screen. Then you can rename, copy, share or delete it. Whoever gets it only needs Liftoff, because the airfoils are included.

## Bring back what you deleted

- **Model:** In the app "Files" it stays under "Recently Deleted" for a while.
- **Your own airfoil:** After you delete it, a message with "Undo" appears at the bottom. Later you cannot bring it back. Models that use the airfoil keep it.

## Wing Designer

Liftoff reads and writes files of the STEP-FOUR Wing Designer (.s4w). You find this under "Shape" at the end of the values, for the wing and for the horizontal tail.

- **Import:** replaces the shape in the open variant. The spar width and the distance of the tail are not in the file and stay as they are. If Liftoff does not know an airfoil, the present one stays. "Undo" brings the old shape back.
- **Export:** writes chords, thicknesses, sweep and the names of the airfoils. Wing Designer needs the coordinates of the airfoils as files of their own. You export them on the page [Airfoils](airfoils.md#edit).
