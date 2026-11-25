<?php
echo "before\n";
trait T {}
class C implements T // refused here
{
}
echo "after\n";
