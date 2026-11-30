<?php
echo "before\n";
interface I { function i(); }
abstract class A { abstract function a(); }
class C extends A implements I
{
    function i() {}
    function a() {}
}
echo "after\n";
