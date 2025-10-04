You pass the image as argument: 
```
image_convert_context.exe "image.png"
```
Or you can add it to the context menu with:
```
reg add "HKLM\SOFTWARE\Classes\SystemFileAssociations\image\shell\Convert" /ve /t REG_SZ /d "Convert" /f
reg add "HKLM\SOFTWARE\Classes\SystemFileAssociations\image\shell\Convert\command" /ve /t REG_SZ /d "\"C:\Users\JohnDoe\image_convert_context.exe\" \"%1\"" /f
```
(Replace the path to the file)
