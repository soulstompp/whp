<?php
echo "before\n";
interface I
{
    function m();
}
class C implements I
{
    public function m() {}
}
echo "after\n";
