<?php
set_exception_handler(fn($e) => print("H\n"));
echo "a\n";
throw new Error("err");
