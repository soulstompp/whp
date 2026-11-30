<?php
// What PHP throws calling what is no function: an array that is no callback, a name written with
// its leading backslash, a method's name that is no string, a by-reference variadic given a
// value, a never-returning method that returns.
foreach ([[1 => 0, 2 => 0], [0 => 'A'], [0 => 'A', 1 => 'b', 2 => 3], [], ['x' => 1, 'y' => 2], [0 => 1, 2 => 2]] as $c) {
    try {
        $c();
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
try {
    ('\bar')();
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
try {
    ('\Foo\bar')();
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
class K
{
    function __call($a, $b)
    {
        echo "call $a\n";
    }
    static function __callStatic($a, $b)
    {
        echo "static $a\n";
    }
}
$k = new K;
foreach ([null, 1, 1.5, true, []] as $b) {
    try {
        $k->$b();
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
    try {
        K::$b();
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
function t(&...$a)
{
}
function u($x, &$y)
{
}
try {
    t(1);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
try {
    t($q, 2);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
try {
    u(1, 2);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
class F
{
    function m()
    {
        $f = function (): never {
        };
        try {
            $f();
        } catch (TypeError $e) {
            echo $e->getMessage(), "\n";
        }
    }
    static function n(): never
    {
    }
}
(new F)->m();
try {
    F::n();
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
function g(): never
{
}
try {
    g();
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
