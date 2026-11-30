<?php
echo "before\n";
interface A {}
class A // refused here
{
}
echo "after\n";
