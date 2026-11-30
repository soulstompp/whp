<?php
echo "before\n";
trait T
{
    function m() {}
}
class P
{
    function m() {}
}
class C extends P
{
    use T;
}
echo "after\n";
