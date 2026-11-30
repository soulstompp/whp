<?php
// A protected destructor out of reach where a call's variable goes: PHP throws in the code the
// call returns to.
class P { protected function __destruct() { echo __METHOD__, "\n"; } }
function f($a) { $x = new P; return 1; }
function g() { return f(2) + 1; }
g();
