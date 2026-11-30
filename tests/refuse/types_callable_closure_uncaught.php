<?php
// A callable parameter takes an arrow function, then throws for a name that is no function.
function f(callable $c) { return $c(); }
echo f(fn() => "arrow\n");
echo f('nope');
