<?php
echo "before\n";
trait T
{
    abstract function m();
}
class C // refused here
{
    use T;
}
echo "after\n";
