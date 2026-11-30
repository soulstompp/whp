<?php
echo "before\n";
interface I { function m(); }
abstract class A implements I {}
class C extends A
{
    function m() {}
}
echo "after\n";
