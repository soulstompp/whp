<?php
echo "before\n";
abstract class A
{
    abstract function a();
    abstract function b();
    abstract function c();
    abstract function d();
}
abstract class C extends A
{
}
echo "after\n";
