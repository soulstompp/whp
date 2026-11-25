<?php
echo "before\n";
trait T
{
    abstract function m();
}
class P
{
    function m() { return "p"; }
}
class C extends P
{
    use T;
}
echo (new C)->m(), "\n";
echo "after\n";
