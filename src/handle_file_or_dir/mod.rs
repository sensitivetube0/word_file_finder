



use std::error::Error;
use std::fs::{self, metadata};

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub struct FilesInPath{
    pub paths:Vec<PathBuf>,
}

impl FilesInPath{

    /// Returns a Option reference to the path at the given index
    /// 
    /// Returns None if the index is out of bounds
    /// Returns Some(reference path) if index is within the Vec

    pub fn get_index_in_paths(&self,index:usize) -> Option<&Path>{
        self.paths.get(index).map(|p| p.as_path())
    }
   
    /// Creates a FilesInPath struct
    /// 
    /// Allows user to pass in either a directory name or file name as an `AsRef<Path>`
    /// Collects all files in the directory including files in child directories
    /// 
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the path does not exist, permissions are denied,
    /// or the path is neither a regular file nor a directory.
    /// 
    /// # Examples
    /// 
    /// let all_files = FilesInPath::new("hello.txt");
    /// 
    /// assert_eq(all_files.paths.len(),1);
    /// 
    pub fn new<P: AsRef<Path>>(path_name:P) -> io::Result<Self>{


        let md = metadata(&path_name)?;
        let path = path_name.as_ref();


        if md.is_file(){
        Ok(
            FilesInPath { paths:vec![path.into()]  }
        )
        }else if md.is_dir(){
            let mut files_as_paths = Self{paths:Vec::new()};

            files_as_paths.handle_dir(path_name)?;

            Ok(files_as_paths)
        
        }else{
            Err(io::Error::new(
                ErrorKind::InvalidInput,
                "path is neither a file nor a directory",
            ))
        }
        
    }

    fn handle_dir<P: AsRef<Path>>(&mut self,path_name:P) -> io::Result<()>{
        let paths = fs::read_dir(path_name)?;



        for path in paths{
            let entry = path?;
    
            if entry.file_type()?.is_file(){

                self.paths.push(entry.path());
            }
            if entry.file_type()?.is_dir(){
            let dir_name =  entry.path();
            self.handle_dir(dir_name)?;
            }
        }


        Ok(())



    }


}





#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const FILE_NAME:&str = "foo.txt";
    const DIR_NAME:&str = "bar/";

    fn tests_setup(){
        println!("STARTING TESTS");
        fs::OpenOptions::new().write(true).create(true).open(FILE_NAME).expect("Failed to create test file");
        fs::create_dir_all(DIR_NAME).expect("Failed to create test directory");


        fs::OpenOptions::new().write(true).create(true).open(DIR_NAME.to_owned() + FILE_NAME).expect("Failed to create test file in directory");

        fs::create_dir_all(DIR_NAME.to_owned() + DIR_NAME).expect("Failed to create nested test directory");
        
        fs::OpenOptions::new().write(true).create(true).open(DIR_NAME.to_owned() + DIR_NAME + FILE_NAME).expect("Failed to create second test file in directory");
    
    }
    fn tests_cleanup(){
        fs::remove_file(FILE_NAME).expect("Tests failed due to remove file error");
        fs::remove_file(DIR_NAME.to_owned() + FILE_NAME).expect("Tests failed due to remove file error");
        fs::remove_file(DIR_NAME.to_owned() + DIR_NAME + FILE_NAME).expect("Tests failed due to remove file error");
        fs::remove_dir(DIR_NAME.to_owned() + DIR_NAME).expect("Tests failed due to remove file error");

        fs::remove_dir(DIR_NAME).expect("Tests failed due to remove dir error");
    }


    #[test]
    fn test_files_in_path_new(){
        tests_setup();
        let file_new_files_in_path = FilesInPath::new(FILE_NAME).expect("Error creating with file name");
        assert_eq!(file_new_files_in_path.paths.len(),1);
        assert_eq!(&file_new_files_in_path.paths[0],FILE_NAME);
        let dir_new_files_in_path = FilesInPath::new(DIR_NAME).expect("Error creating with file name");
        let nested_path = DIR_NAME.to_owned() + FILE_NAME;
        let other_nested_path = DIR_NAME.to_owned() + DIR_NAME + FILE_NAME;
        assert_eq!(dir_new_files_in_path.paths.len(),2);
        assert_eq!(&dir_new_files_in_path.paths[0],nested_path.as_str());
        assert_eq!(&dir_new_files_in_path.paths[1],other_nested_path.as_str());



        tests_cleanup();
    }
}

