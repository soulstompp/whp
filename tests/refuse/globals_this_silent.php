<?php
$n = "this";
var_dump(isset($GLOBALS["this"]), isset($GLOBALS[$n]), empty($GLOBALS["this"]));
var_dump(isset($this), empty($this), isset(${"this"}), empty(${"this"}));
var_dump(isset($$n), empty($$n), isset($$n[0]));
echo $GLOBALS["this"] ?? "none", "\n";
echo $$n ?? "none", "\n";
unset($GLOBALS["this"], $GLOBALS[$n], $$n);
function f() {
    $n = "this";
    var_dump(isset($this), isset(${"this"}), isset($$n), isset($GLOBALS["this"]));
    unset($GLOBALS["this"], $$n);
}
f();
echo "b\n";
