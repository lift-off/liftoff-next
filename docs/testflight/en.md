# TestFlight, English

## Beta app description

Liftoff designs model gliders: wing, airfoil, tail, center of gravity, performance, spar and wing joiner. Everything is calculated on the device, without an account and without internet. This is an early beta for iPhone and iPad. Keep copies of your models, and check the values before you build from them. Spar and joiner values contain no safety margin.

## What to test

- Fixed, with changed values: changing the airfoil of a single section (Draft, Shape) now also takes over the thickness, and the spar is calculated with it. Saved models stay unchanged. Is the thickness right after the change?
- New: "Find more airfoils…" under "Airfoils". Download an airfoil there and bring it into Liftoff with "Files…". Does this work on your device?
- V-tail under Draft, Shape. Change the opening angle and put the model into the room in real size: does the tail look right? The calculation is not yet confirmed with real models.
- "Build the spar" under Build, Spar. Count the rovings of the carbon spar, close the model and open it again. Is the progress still right?
- Open a sample and change wingspan, weight and airfoil.
- Look at all pages. The iPhone has four areas at the bottom and their pages at the top, the iPad has a sidebar. Do you find everything?
- In the test flight, move the center of gravity far back and see what happens after the crash.
- Create your own model, close it and open it again, also from iCloud Drive.
- Import a model of the old Liftoff (.mdl).
- Print a report or the plan in full size, and measure it.

Do you build models yourself? Then help with open questions, for example about spar, center of gravity and decalage. One answer already helps, just add the number of the question. The list is in German, answers in English are welcome:
https://github.com/lift-off/liftoff-next/blob/main/docs/help-review.md

Send feedback directly from TestFlight, best with a screenshot, or to liftoff@idev.ch.

## Notes for the review by Apple

Liftoff is a design tool for people who build model gliders. It calculates center of gravity, stability, performance and spar from the dimensions of a model.

The app needs no account, no server and no purchase. All features are available at once. To try it, tap a sample on the first screen, then change a value, such as the wingspan. The results change at once.

Models are files of the user, in iCloud Drive, on the device or in another folder. The app collects no data. The view in real size opens the AR viewer of iOS and needs a real device.
