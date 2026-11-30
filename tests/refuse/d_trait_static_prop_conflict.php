<?php
echo "before\n";
trait T
{
    public static $s = 1;
}
class C // refused here
{
    use T;
    public static $s = 2;
}
echo "after\n";
