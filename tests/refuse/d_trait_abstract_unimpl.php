<?php
echo "before\n";
trait T
{
    abstract function m();
}
class C
{
    use T;
}
echo "after\n";
