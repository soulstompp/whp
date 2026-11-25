<?php
echo "before\n";
class A
{
    function m() {}
}
class B extends A
{
    function m() {}
}
echo "after\n";
