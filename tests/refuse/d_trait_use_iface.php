<?php
echo "before\n";
interface I {}
class C // refused here
{
    use I;
}
echo "after\n";
