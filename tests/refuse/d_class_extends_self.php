<?php
echo "before\n";
class A extends A // refused here
{
}
echo "after\n";
