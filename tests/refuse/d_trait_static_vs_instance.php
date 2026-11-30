<?php
echo "before\n";
trait T
{
    public static $s = 1;
}
class C // refused here
{
    use T;
    public $s = 1;
}
echo "after\n";
