<?php
// A static property read as an object's: the running code's class's own private one is reached on
// an object of it, PHP noticing and warning.
class A
{
    private static $a = "a";
    private static $b = "b";
    public static $d = "d";
    protected static $e = 'e';
    public function f()
    {
        var_dump($this->a, $this->b, $this->d, $this->e);
    }
}
class B extends A
{
    private static $a = "a1";
    protected static $b = "b1";
}
(new A)->f();
(new B)->f();
$x = new A;
var_dump($x->d);
try {
    var_dump($x->e);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
try {
    var_dump($x->a);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
