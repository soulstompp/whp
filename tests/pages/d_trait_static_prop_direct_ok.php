<?php
echo "before\n";
trait T
{
    public static $s = 1;
}
class C
{
    use T;
}
echo C::$s, "\n";
echo "after\n";
