<?php
// An object taken as a number: 1, with PHP's warning as a cast and its notice as a comparison.
class A {}
class H { public $v = 0; }
enum E { case X; }
var_dump((int) new A);
var_dump((float) new A);
var_dump((int) E::X);
var_dump((int) function () {});
var_dump((bool) new A);
var_dump(intval(new A), floatval(new A));
$v = new A; settype($v, "int"); var_dump($v);
var_dump(new H == 1);
var_dump(new H == 0.0);
var_dump(new H < 5);
var_dump(1 < new A);
var_dump(new H == "1");
var_dump(E::X == 1);
var_dump([new A] == [1]);
var_dump([1, new A] <=> [1, 2]);
$f = function () {};
var_dump($f == 1, $f == true, $f == "x");
var_dump(in_array(1, [new A]));
var_dump(max(new A, 2));
var_dump(@(int) new A);
var_dump(error_get_last()['message']);
echo "end\n";
