<?php
echo "before\n";
trait T
{
    public $x = 1;
}
class C // refused here
{
    use T;
    public $x = 2;
}
echo "after\n";
