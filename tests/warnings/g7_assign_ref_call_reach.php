<?php
// A call's value assigned by reference into an element: the element is reached first, with
// what that meets, and only then the notice.
function val() { return 42; }
$full = [PHP_INT_MAX => "foo"];
try { $full[] =& val(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
var_dump(count($full));
$s = "abc";
try { $s[0] =& val(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$i = 5;
try { $i[] =& val(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$f = false;
$f[] =& val();
var_dump($f);
$n = null;
$n['a']['b'] =& val();
var_dump($n);
$x =& val();
var_dump($x);
