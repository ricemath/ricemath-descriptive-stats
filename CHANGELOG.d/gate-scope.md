# Gate scope

- A review (SKYBUILD_REVIEW_BASE set) runs only the gate steps of the languages that its change touches; a failing step of that shorter gate runs the whole gate. The merge gate runs every step, as before.
