<?php
echo "before\n";
trait T
{
    public static $s = 1;
}
class C
{
    use T;
    public static $s = 1;
}
echo C::$s, "\n";
echo "after\n";
