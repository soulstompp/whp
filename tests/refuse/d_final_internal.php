<?php
echo "before\n";
class C extends Closure // refused here
{
}
echo "after\n";
