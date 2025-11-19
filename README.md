# Treemaker
Creates a filesystem tree structure from a directory tree. 

## Usage
``` sh
cat dir_tree.txt | treemaker
```

## Making the tree
You can easily make the path by using `tree`:
``` sh
tree -F --noreport > dir_tree.txt
```

## Example
```
./
├── example/
│   ├── dir1/
│   │   └── file3.txt
│   ├── dir2/
│   │   ├── dir3/
│   │   │   └── dir4.example/
│   │   │       ├── file5.txt
│   │   │       └── file6
│   │   └── file4.txt
│   ├── file1.txt
│   └── file2
└── example2/
    ├── dir1/
    │   ├── file2.txt
    │   └── file3
    └── file1.txt
```