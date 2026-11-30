<?php
echo "before\n";
trait T
{
    public $x = 1;
}
class C // refused here
{
    use T;
    protected $x = 1;
}
echo "after\n";
