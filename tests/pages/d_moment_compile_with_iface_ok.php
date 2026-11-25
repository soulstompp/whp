<?php
echo "before\n";
interface I {}
abstract class C implements I
{
    abstract function m();
}
echo "after\n";
