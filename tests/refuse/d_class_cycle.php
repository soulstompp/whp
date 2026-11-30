<?php
echo "before\n";
class A extends B
{
}
class B extends A
{
}
echo "after\n";
