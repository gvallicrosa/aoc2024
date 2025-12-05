use std::collections::VecDeque;
use std::fmt;

enum Block {
    Free(usize),
    File(usize),
}

#[derive(Debug, Clone)]
struct CompactBlock {
    size: usize,
    id: Option<usize>,
}

impl fmt::Display for CompactBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            if self.id.is_some() {
                (0..self.size)
                    .map(|_| format!("{}", self.id.unwrap()))
                    .collect::<String>()
            } else {
                (0..self.size).map(|_| ".").collect::<String>()
            }
        )
    }
}

enum Byte {
    Free,
    File(usize),
}

impl fmt::Display for Byte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Byte::Free => ".".to_owned(),
                Byte::File(id) => format!("{}", id),
            }
        )
    }
}

fn main() -> Result<(), std::io::Error> {
    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let blocks: Vec<_> = line
            .chars()
            .enumerate()
            .map(|(i, c)| {
                let value = c.to_digit(10).unwrap() as usize;
                if i % 2 == 0 {
                    Block::File(value)
                } else {
                    Block::Free(value)
                }
            })
            .collect();

        let mut disk = VecDeque::new();
        let mut file_id = 0;
        for block in blocks.iter() {
            match block {
                Block::File(count) => {
                    for _ in 0..*count {
                        disk.push_back(Byte::File(file_id));
                    }
                    file_id += 1;
                }
                Block::Free(count) => {
                    for _ in 0..*count {
                        disk.push_back(Byte::Free);
                    }
                }
            }
        }

        // part 1
        // defragment
        let mut defragmented = Vec::new();
        while !disk.is_empty() {
            // for d in disk.iter() {
            //     print!("{}", d);
            // }
            // print!(" ==> ");
            // for d in defragmented.iter() {
            //     print!("{}", d);
            // }
            // println!("");
            match disk.pop_front().unwrap() {
                Byte::File(id) => defragmented.push(Byte::File(id)),
                Byte::Free => {
                    // println!("front free");
                    loop {
                        // take first file from the back
                        match disk.pop_back() {
                            None => {
                                // println!("back empty");
                                break;
                            } // end
                            Some(byte) => match byte {
                                Byte::Free => {
                                    // println!("back free");
                                    continue;
                                }
                                Byte::File(id) => {
                                    defragmented.push(Byte::File(id));
                                    break;
                                }
                            },
                        }
                    }
                }
            }
        }

        let mut sum = 0;
        for (i, b) in defragmented.iter().enumerate() {
            // print!("{}", b);
            if let Byte::File(id) = b {
                sum += i * id;
            }
        }
        dbg!(sum);

        // part 2
        // compact
        {
            // create CompactBlock disk
            let mut disk = VecDeque::new();
            let mut file_id = 0;
            for block in blocks {
                match block {
                    Block::Free(size) => disk.push_back(CompactBlock {
                        size: size,
                        id: None,
                    }),
                    Block::File(size) => {
                        disk.push_back(CompactBlock {
                            size: size,
                            id: Some(file_id),
                        });
                        file_id += 1;
                    }
                }
            }
            file_id -= 1; // first file to move
            loop {
                // for d in disk.iter() {
                //     print!("{}", d);
                // }
                // println!("");
                // get file copy
                let (file_index, file_block) = get_index_and_file(&disk, &file_id);
                // look for space
                let temp = get_index_and_free(&disk, &file_block.size, &file_index);
                // enough space
                if temp.is_some() {
                    let (free_index, free_block) = temp.unwrap();
                    // remove file
                    remove_file_from_disk(&mut disk, file_index);
                    // remove free
                    disk.remove(free_index);
                    // add remaining space
                    if free_block.size > file_block.size {
                        disk.insert(
                            free_index,
                            CompactBlock {
                                size: free_block.size - file_block.size,
                                id: None,
                            },
                        );
                    }
                    // add file
                    disk.insert(free_index, file_block);
                }
                // end
                if file_id == 0 {
                    break;
                }
                file_id -= 1;
            }
            // recreate bytes
            let mut bytes = Vec::new();
            for block in disk.iter() {
                if block.id.is_some() {
                    for _ in 0..block.size {
                        bytes.push(Byte::File(block.id.unwrap()));
                    }
                } else {
                    for _ in 0..block.size {
                        bytes.push(Byte::Free);
                    }
                }
            }
            // count
            let mut sum = 0;
            for (i, b) in bytes.iter().enumerate() {
                // print!("{}", b);
                if let Byte::File(id) = b {
                    sum += i * id;
                }
            }
            dbg!(sum);
        }
    }

    Ok(())
}

fn get_index_and_file(disk: &VecDeque<CompactBlock>, file_id: &usize) -> (usize, CompactBlock) {
    for (i, block) in disk.iter().enumerate() {
        // file
        if block.id.is_some() {
            if block.id.unwrap() == *file_id {
                return (i, block.clone());
            }
        }
    }
    unreachable!();
}
fn get_index_and_free(
    disk: &VecDeque<CompactBlock>,
    minimum_size: &usize,
    max_index: &usize,
) -> Option<(usize, CompactBlock)> {
    for (i, block) in disk.iter().enumerate() {
        if i >= *max_index {
            break;
        }
        // free
        if block.id.is_none() {
            if block.size >= *minimum_size {
                return Some((i, block.clone()));
            }
        }
    }
    None
}

fn remove_file_from_disk(disk: &mut VecDeque<CompactBlock>, file_index: usize) -> () {
    // join the neigbors free space
    let mut delete_indexs = Vec::new();
    // the file
    delete_indexs.push(file_index);
    let mut free_size = disk[file_index].size;
    // the previous
    if file_index > 0 && disk[file_index - 1].id.is_none() {
        delete_indexs.push(file_index - 1);
        free_size += disk[file_index - 1].size;
    }
    // the next
    if file_index + 1 < disk.len() && disk[file_index + 1].id.is_none() {
        delete_indexs.push(file_index + 1);
        free_size += disk[file_index + 1].size;
    }
    // delete them
    delete_indexs.sort();
    for index in delete_indexs.iter().rev() {
        disk.remove(*index);
    }
    // add new free
    disk.insert(
        delete_indexs[0], // at lowest index
        CompactBlock {
            size: free_size,
            id: None,
        },
    );
}
