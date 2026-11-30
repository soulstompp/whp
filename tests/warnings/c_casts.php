<?php
// The names PHP 8.5 deprecates for its casts, however they are spelled, cast as their twins do.
var_dump((INTEGER) "5", ( integer ) "6", (Boolean) 0, (DOUBLE)"2", (	binary	) 7);
var_dump((integer) 1.9, (boolean) "", (double) "1e3", (binary) 1.5);
function f() { return (integer) "7" + (int) "1"; }
var_dump(f());
