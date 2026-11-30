<?php
// __METHOD__ in a class outside its methods is empty.
class C { const A = __METHOD__; public $p = __METHOD__; public static $s = __METHOD__; function f() { return __METHOD__; } }
trait T { const B = __METHOD__; public $q = __METHOD__; }
class D { use T; }
var_dump(C::A, (new C)->p, C::$s, (new C)->f(), D::B, (new D)->q);
