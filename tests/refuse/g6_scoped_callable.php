<?php
class A
{
    static function m($x)
    {
        return $x * 2;
    }
    function t()
    {
        var_dump(array_map([$this, 'm'], [1]));
        var_dump(array_map('self::m', [1])); // refused here
    }
}
(new A)->t();
