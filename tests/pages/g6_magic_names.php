<?php
// A method named by a string holding a NUL byte: no method has that name, and `__call` and
// `__callStatic` are given the bytes before the NUL. Methods named by a variable's variable, and
// `__callStatic` reached through a callable.
class L
{
    function f()
    {
        echo "f\n";
    }
    function __call($a, $b)
    {
        echo "call [", strlen($a), " ", str_replace("\0", "0", $a), "]\n";
    }
    static function __callStatic($a, $b)
    {
        echo "static [", strlen($a), " ", str_replace("\0", "0", $a), "] ", count($b), "\n";
        return 7;
    }
}
$l = new L;
foreach (["f\0x", "g\0x", "\0", "\0y", ""] as $n) {
    $l->$n();
    L::$n();
}
class Foo
{
    static public function a()
    {
        print "a\n";
    }
}
$a = 'a';
$b = 'a';
$class = 'Foo';
Foo::$a();
Foo::$$b();
$class::$a();
$class::$$b();
var_dump('L::foo'());
var_dump(['L', 'foo'](1));
var_dump(call_user_func('L::bar', 1, 2));
var_dump(call_user_func(['L', 'baz']));
var_dump(call_user_func_array('L::qux', [1]));
var_dump(array_map('L::m', [1, 2]));
var_dump(is_callable('L::zz'), is_callable(['L', 'zz']));
$f = 'L::dyn';
var_dump($f(3));
