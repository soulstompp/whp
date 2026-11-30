<?php
// `Closure::fromCallable()` throws for what is no callback in its own words; a first-class
// callable of a function shows its statics; a private `__invoke` is called by calling the object;
// a callable of `::` finds the class's own method before a private one of the scope's.
class A
{
    public function method()
    {
    }
    private static function p()
    {
    }
}
foreach (['nofunc', ['A', 'method'], ['A', 'nom'], 'A::method', ['A', 'p'], 5, ['Nope', 'x']] as $c) {
    try {
        Closure::fromCallable($c);
        echo "made\n";
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
function func()
{
    static $i;
}
function g()
{
    static $n = 0, $s = 'x';
    $n++;
    return $n;
}
var_dump(func(...));
$y = g(...);
var_dump($y);
g();
var_dump($y);
print_r($y);
echo "\n";
class C
{
    function m()
    {
        static $k = 3;
    }
    static function s()
    {
        static $q;
    }
}
var_dump((new C)->m(...), C::s(...));
class Inv
{
    public function __invoke($x = 1)
    {
        return __CLASS__ . $x . "\n";
    }
}
$b = new Inv;
echo $b(), $b(2), call_user_func($b, 3), array_map($b, [4])[0];
class Foo
{
    public function run()
    {
        return call_user_func(array('Bar', 'getValue'));
    }
    private static function getValue()
    {
        return 'Foo';
    }
    public static function out()
    {
        echo static::value(), "\n";
    }
    private static function value()
    {
        return 'Foo';
    }
    private function w()
    {
        return 'Fw';
    }
    function t()
    {
        echo static::w(), " ", Bar::w(), " ", self::w(), " ", $this->w(), "\n";
    }
}
class Bar extends Foo
{
    public static function getValue()
    {
        return 'Bar';
    }
    protected static function value()
    {
        return 'Bar';
    }
    public function w()
    {
        return 'Bw';
    }
}
class Baz extends Foo
{
}
var_dump((new Bar)->run());
Foo::out();
Bar::out();
Baz::out();
(new Bar)->t();
