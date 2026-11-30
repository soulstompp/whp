<?php
// A `return` inside a try statement inside a loop inside another try statement: what the loop
// holds goes at the return, and a throw out of its destructor is the outer statement's.
class thr { public $y; function __destruct() { echo "dtor\n"; throw new Exception("d"); } }
function p() {
    try {
        foreach (new thr as $y) {
            try { return 1; } catch (Exception $e) { echo "inner\n"; }
        }
    } catch (Exception $e) { echo "outer\n"; }
    return 2;
}
var_dump(p());
