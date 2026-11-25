<?php
echo "before\n";
if (true) {
    trait T { function hi() { return "hi"; } }
}
class C
{
    use T;
}
echo (new C)->hi(), "\n";
echo "after\n";
