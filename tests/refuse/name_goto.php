<?php
echo "a\n";
goto end; // refused here
echo "b\n";
end:
echo "c\n";
