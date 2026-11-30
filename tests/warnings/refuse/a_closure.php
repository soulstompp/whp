<?php
// An assertion holding a closure, which PHP writes back with its body, whp does not describe yet.
echo "before\n";
var_dump(assert(true));
assert(fn() => 1 === 2); // refused here
echo "after\n";
