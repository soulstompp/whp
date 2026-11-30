<?php
echo "before\n";
trait T
{
    public int $x = 1;
}
class C // refused here
{
    use T;
    public $x = 1;
}
echo "after\n";
