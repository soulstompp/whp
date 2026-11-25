<?php
echo "before\n";
interface I {}
class P implements I {}
class C extends P implements I
{
}
echo implode(",", class_implements("C")), "\n";
echo "after\n";
