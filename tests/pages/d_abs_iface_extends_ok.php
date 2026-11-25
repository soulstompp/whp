<?php
echo "before\n";
interface I { function m(); }
interface J extends I { function n(); }
class C implements J
{
    function n() {}
    function m() {}
}
echo "after\n";
