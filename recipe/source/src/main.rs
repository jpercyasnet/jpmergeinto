mod fdox;
extern crate image as create_image;
mod dump_file;
mod mergepressm;
mod todirpressm;
mod get_fromdirlistm;
mod gen_merge;
mod dateinname_merge;
mod celldatename_merge;
mod todirrefreshm;
mod get_prevafterm;
mod get_dirlistc;

use get_fromdirlistm::get_fromdirlistm;
use todirpressm::todirpressm;
use mergepressm::mergepressm;
use todirrefreshm::todirrefreshm;
use get_prevafterm::get_prevafterm;
use get_dirlistc::get_dirlistc;
use crate::fdox::Fdfilter;
use crate::fdox::FdFileMessage;
use crate::fdox::FdFile;
use crate::fdox::fdview_controls;
use crate::fdox::fdempty_message;

use iced::widget::{Column, text, column, button, Row, row, image, Space,
                   text_input, Radio, horizontal_space, container, scrollable, checkbox};
use iced::{Element, Task, Length, Alignment, Color, Center, Theme};

use std::path::Path;

fn main() -> iced::Result {
     let widthxx: f32 = 1050.0;
     let heightxx: f32 = 650.0;
     iced::application(MainX::title, MainX::update, MainX::view)
        .window_size((widthxx, heightxx))
        .theme(|_| Theme::SolarizedDark)
        .run_with(MainX::new)

}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UseChoice {
    GEN,
    DIN,
    PDN,
    DDT,
}

impl Default for UseChoice {
    fn default() -> Self {
        UseChoice::GEN
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DtChoice {
    DT,
    OD,
    OT,
}

impl Default for DtChoice {
    fn default() -> Self {
        DtChoice::DT
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ABChoice {
    After,
    Before,
}

impl Default for ABChoice {
    fn default() -> Self {
        ABChoice::After
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageChoice {
    MAIN,
//--------file dialog choice
    FD,
    TD,
 }

impl Default for PageChoice {
    fn default() -> Self {
        PageChoice::MAIN
    }
}

struct MainX {
    filter: Filter,
    filterf: Filterf,
    images: Vec<ImageItem>,
    files: Vec<File>,
    fromdir_value: String,
    todir_value: String,
    msg_value: String,
    mess_color: Color,
    size_value: String,
    usechoice_value: UseChoice,
    dtchoice_value: DtChoice,
    abchoice_value: ABChoice,
    currexist: bool,
    currrgb: Vec<u8>,
    currwidth: u32,
    currheight: u32,
    prevexist: bool,
    prevrgb: Vec<u8>,
    prevwidth: u32,
    prevheight: u32,
    afterexist: bool,
    afterrgb: Vec<u8>,
    afterwidth: u32,
    afterheight: u32,
//    screenwidth: f32,
// --- file dialog variables
//    scrol_value: String,
    pagechoice_value: PageChoice,
    dirset: u32,
    fdoutdir_value: String,
    fdfilter: Fdfilter,
    fdfiles: Vec<FdFile>,
    fdgetdiritems: bool,

}
#[derive(Clone, Debug)]
enum Message {
    PageRadioSelected(PageChoice),
// main program
    FilterChanged(Filter),
    FilterChangedf(Filterf),
    ImageMessage(usize, ImageMessage),
    FileMessage(usize, FileMessage),
    PreviewPressed,
    MergePressed,
    SizeChanged(String),
    UseRadioSelected(UseChoice),
    DtRadioSelected(DtChoice),
    ABRadioSelected(ABChoice),
// --- file dialog messages
    FdSetDirPressed,
    FdListPressed,
    FdChgDirPressed,
    FdFilterChanged(Fdfilter),
    FdFileMessage(usize, FdFileMessage),
    FdGetDirItemsChk(bool),
    FdNewoutdir(String),
    FdChgDir2Pressed,
}

impl MainX {
    fn new() -> (Self, iced::Task<Message>) {
        (  MainX {
                filter:Filter::All,
                filterf:Filterf::All,
                images:Vec::<ImageItem>::new(),
                files:Vec::<File>::new(),
                fromdir_value: "no directory".to_string(),
                todir_value: "no directory".to_string(),
                mess_color: Color::from([0.5, 0.5, 1.0]),
                msg_value: " ".to_string(),
                size_value: "140".to_string(),
                usechoice_value:UseChoice::GEN,
                dtchoice_value:DtChoice::DT,
                abchoice_value:ABChoice::After,
                currexist: false,
                currrgb: Vec::<u8>::new(),
                currheight: 0,
                currwidth: 0,
                prevexist: false,
                prevrgb: Vec::<u8>::new(),
                prevwidth: 0,
                prevheight: 0,
                afterexist: false,
                afterrgb: Vec::<u8>::new(),
                afterwidth: 0,
                afterheight: 0,
//                screenwidth: 1050.0 as f32,
// --- file dialog variables
//                scrol_value: " No directory selected \n \
//                            ".to_string(),
                pagechoice_value: PageChoice::MAIN,
                dirset: 0,
                fdoutdir_value: String::new(),
                fdfilter:Fdfilter::All,
                fdfiles:Vec::<FdFile>::new(),
                fdgetdiritems: false,
           },
            Task::none(),
        )

    }

    fn title(&self) -> String {
        String::from("Merge Into")
    }

    fn update(&mut self, message: Message) -> Task<Message>  {
        let command = match message {

            Message::PageRadioSelected(xchoice) => {
                let mut strx: String = " good value".to_string();
                self.mess_color = Color::from([0.0, 1.0, 0.0]);
                match xchoice {
                    PageChoice::MAIN => {
                             strx = "page choice main selected".to_string();
                             self.dirset = 0;
                    },
                    PageChoice::FD => {
                             let mut icon_int1 = 0;
                             if self.size_value.len() == 0 { 
                                 strx = "********* List: Icon has no value **********".to_string();
                                 self.mess_color = Color::from([1.0, 0.0, 0.0]);
                             } else {
                                 let icon_int: i32 = self.size_value.parse().unwrap_or(-99);
                                 if icon_int > 0 {
                                     if (icon_int < 50) | (icon_int > 255) {
                                         strx = "********* List: Icon not between 50 and 255 **********".to_string();
                                         self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                     } else {
                                         icon_int1 = icon_int;
                                     }
                                 } else if icon_int == -99 {
                                     strx = "********* List: Icon is not an integer **********".to_string();
                                     self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                 } else {
                                     strx = "********* List: Icon Size not positive integer **********".to_string();
                                     self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                 }
                             }
                             if icon_int1 > 0 {
                                 strx = "get from directory selected".to_string();
                                 self.dirset = 1;
                                 let (errcd, errstr, newdir, listitems) = get_dirlistc(self.fromdir_value.clone(), self.fdgetdiritems.clone());
                                 if errcd == 0 {
                                     self.fdfiles.clear();                         
                                     self.fdoutdir_value = newdir.to_string();
                                     let listitemlen = listitems.len();
                                     let newtoi = listitemlen as i32 ;
                                     for indexi in 0..newtoi {
                                          self.fdfiles.push(FdFile::new(listitems[indexi as usize].clone()));
                                     } 
                                 } else {
                                     self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                     strx = errstr;
                                 }
                             }
                    },
                    PageChoice::TD => {
                             strx = "get to directory selected".to_string();
                             self.dirset = 2;
                             let (errcd, errstr, newdir, listitems) = get_dirlistc(self.todir_value.clone(), self.fdgetdiritems.clone());
                             if errcd == 0 {
                                 self.fdfiles.clear();                         
                                 self.fdoutdir_value = newdir.to_string();
                                 let listitemlen = listitems.len();
                                 let newtoi = listitemlen as i32 ;
                                 for indexi in 0..newtoi {
                                      self.fdfiles.push(FdFile::new(listitems[indexi as usize].clone()));
                                 } 
                                 self.mess_color = Color::from([0.0, 1.0, 0.0]);
                             } else {
                                 self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                 strx = errstr;
                             }
                    },
                };
                self.pagechoice_value = xchoice;
                self.msg_value = strx.to_string();
                Task::none()
            }
// main program message
                    Message::FilterChanged(filter) => {
                        self.filter = filter;

                        Task::none()
                    }
                    Message::FilterChangedf(filterf) => {
                        self.filterf = filterf;

                        Task::none()
                   }
                   Message::ImageMessage(i, image_message) => {
                        if let Some(image) = self.images.get_mut(i) {

                            image.update(image_message);

                               Task::none()
                        } else {
                            Task::none()
                        }
                    }
                    Message::FileMessage(i, file_message) => {
                        if let Some(file) = self.files.get_mut(i) {

                            file.update(file_message);

                               Task::none()
                        } else {
                            Task::none()
                        }
                    }

                    Message::PreviewPressed => {
                        let files_selected = self.files.iter().filter(|fileitem| fileitem.completed).count();
                        if files_selected < 1 {
                            self.msg_value = "no TO image selected".to_string();
                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                        } else if files_selected > 1 {
                            self.msg_value = "more than 1 TO image selected".to_string();
                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                        } else {
                            let mut toimagestr: String = " ".to_string();
                            for filesy in self.files.iter() {
                                 if filesy.completed {
                                     toimagestr = filesy.description.clone();
                                 }
                            }
                            let (errcode, errstr, namepo, nameao) = get_prevafterm(self.todir_value.clone(), toimagestr.clone());
                            if errcode != 0 {
                                self.msg_value = errstr.to_string();
                                self.mess_color = Color::from([1.0, 0.0, 0.0]);
                            } else {
                                self.msg_value = format!("preview images is -{}-, -{}-, -{}-", namepo, toimagestr, nameao);
                                self.mess_color = Color::from([0.0, 1.0, 0.0]);
                                let sizetxt = self.size_value.clone();
                                if sizetxt.len() == 0 { 
                                    self.msg_value = "********* List: Icon has no value **********".to_string();
                                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                } else {
                                    let icon_int: i32 = sizetxt.parse().unwrap_or(-99);
                                    if icon_int > 0 {
                                        if (icon_int < 50) | (icon_int > 255) {
                                            self.msg_value = "********* List: Icon not between 50 and 255 **********".to_string();
                                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                        } else {
                                            let fullpathc = self.todir_value.clone() + "/" + &toimagestr.clone();
//                                            println!("fullpathc -{}- ", fullpathc);
                                            let mut newwidth: u32;
                                            let mut newheight: u32;
                                            if let Ok((iwidth, iheight)) = create_image::image_dimensions(fullpathc.clone()) {
                                                if iwidth > iheight {
                                                    newwidth = icon_int.clone() as u32;
                                                    newheight = icon_int as u32 * iheight / iwidth;
                                                } else {
                                                    newheight = icon_int.clone() as u32;
                                                    newwidth = icon_int as u32 * iwidth / iheight;
                                                }
                                                let loadimg = create_image::open(fullpathc.clone()).unwrap();
                                                let imgbuffer = create_image::imageops::thumbnail(&loadimg, newwidth, newheight);
                                                self.currrgb = imgbuffer.into_vec();
                                                self.currexist = true;
                                                self.currheight = newheight;
                                                self.currwidth = newwidth;
                                                let mut errset = 0;
                                                if namepo != " " {
                                                    let fullpathp = self.todir_value.clone() + "/" + &namepo;
//                                                    println!("fullpathp -{}- ", fullpathp);
                                                    if let Ok((iwidthp, iheightp)) = create_image::image_dimensions(fullpathp.clone()) {
                                                        if iwidthp > iheightp {
                                                            newwidth = icon_int.clone() as u32;
                                                            newheight = icon_int as u32 * iheightp / iwidthp;
                                                        } else {
                                                            newheight = icon_int.clone() as u32;
                                                            newwidth = icon_int as u32 * iwidthp / iheightp;
                                                        }
                                                        let loadimgp = create_image::open(fullpathp.clone()).unwrap();
                                                        let imgbufferp = create_image::imageops::thumbnail(&loadimgp, newwidth, newheight);
                                                        self.prevrgb = imgbufferp.into_vec();
                                                        self.prevexist = true;
                                                        self.prevheight = newheight;
                                                        self.prevwidth = newwidth;
                                                    } else {
                                                        errset = 1;
                                                        self.msg_value = format!("**** error getting previous image {}*****", fullpathp);
                                                        self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                                    }  
                                                } else {
                                                    self.prevexist = false;
                                                } 
                                                if nameao != " " {
                                                    let fullpatha = self.todir_value.clone() + "/" + &nameao;
//                                                    println!("fullpatha -{}- ", fullpatha);
                                                    if let Ok((iwidtha, iheighta)) = create_image::image_dimensions(fullpatha.clone()) {
                                                        if iwidtha > iheighta {
                                                            newwidth = icon_int.clone() as u32;
                                                            newheight = icon_int as u32 * iheighta / iwidtha;
                                                        } else {
                                                            newheight = icon_int.clone() as u32;
                                                            newwidth = icon_int as u32 * iwidtha / iheighta;
                                                        }
                                                        let loadimga = create_image::open(fullpatha.clone()).unwrap();
                                                        let imgbuffera = create_image::imageops::thumbnail(&loadimga, newwidth, newheight);
                                                        self.afterrgb = imgbuffera.into_vec();
                                                        self.afterexist = true;
                                                        self.afterheight = newheight;
                                                        self.afterwidth = newwidth;
                                                    } else {
                                                        errset = 2;
                                                        self.msg_value = format!("**** error getting after image {}*****", fullpatha);
                                                        self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                                    }  
                                                } else {
                                                    self.afterexist = false;
                                                } 
                                                if errset == 0 {
                                                    self.msg_value = format!("got preview images {} -- {} -- {}", namepo, toimagestr.clone(), nameao);
                                                    self.mess_color = Color::from([0.0, 1.0, 0.0]);
                                                }
                                            } else {
                                                self.msg_value = format!("**** error getting current image {}*****", fullpathc);
                                                self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                            }
                                        }
                                    } else if icon_int == -99 {
                                            self.msg_value = "********* List: Icon is not an integer **********".to_string();
                                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                    } else {
                                            self.msg_value = "********* List: Icon Size not positive integer **********".to_string();
                                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                    }
                                }
                            }
                        };
                        Task::none()
                     }
                    Message::MergePressed => {
// check if selections
                       let images_selected = self.images.iter().filter(|imageitem| imageitem.completed).count();
                       if images_selected < 1 {
                           self.msg_value = "no FROM image selected".to_string();
                           self.mess_color = Color::from([1.0, 0.0, 0.0]);
                       } else if images_selected > 1 {
                           self.msg_value = "more than 1 FROM image selected".to_string();
                           self.mess_color = Color::from([1.0, 0.0, 0.0]);
                       } else {
                           let files_selected = self.files.iter().filter(|fileitem| fileitem.completed).count();
                           if files_selected < 1 {
                               self.msg_value = "no TO image selected".to_string();
                               self.mess_color = Color::from([1.0, 0.0, 0.0]);
                           } else if files_selected > 1 {
                               self.msg_value = "more than 1 TO image selected".to_string();
                               self.mess_color = Color::from([1.0, 0.0, 0.0]);
                           } else {
                               let mut fromimagestr: String = " ".to_string();
                               for imagesy in self.images.iter() {
                                    if imagesy.completed {
                                       fromimagestr = imagesy.description.clone();
                                    }
                               }
                               let mut toimagestr: String = " ".to_string();
                               for filesy in self.files.iter() {
                                    if filesy.completed {
                                       toimagestr = filesy.description.clone();
                                    }
                               }
                               let struse = match self.usechoice_value {
                                               UseChoice::GEN => "gen".to_string(),
                                               UseChoice::DIN => "din".to_string(),
                                               UseChoice::PDN => "pdn".to_string(),
                                               UseChoice::DDT => "ddt".to_string() };
                               let strdt = match self.dtchoice_value {
                                               DtChoice::DT => "dt".to_string(),
                                               DtChoice::OD => "od".to_string(),
                                               DtChoice::OT => "ot".to_string() };
                               let strab = match self.abchoice_value {
                                               ABChoice::After => "after".to_string(),
                                               ABChoice::Before => "before".to_string()};
                               let (errcode, errstr) = mergepressm(fromimagestr, toimagestr, self.fromdir_value.clone(),
                                                                self.todir_value.clone(), struse, strdt, strab);
                               if errcode == 0 {
                                   let (errcodea, errstra, listitems) = todirrefreshm(self.todir_value.clone());
                                   if errcodea  == 0 {
                                       self.files.clear();                         
                                       let listitemlen = listitems.len();
                                       let newtoi = listitemlen as i32 ;
                                       for indexi in 0..newtoi {
                                            self
                                              .files
                                              .push(File::new(listitems[indexi as usize].clone()));
                                       } 
                                       self.mess_color = Color::from([0.0, 1.0, 0.0]);
                                       self.msg_value = errstr.to_string();
                                   } else {
                                       self.msg_value = errstra.to_string();
                                       self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                   }                                
                               } else {
                                   self.msg_value = errstr.to_string();
                                   self.mess_color = Color::from([1.0, 0.0, 0.0]);
                               }                                
                           }
                       };
                       Task::none()
                    }
                    Message::UseRadioSelected(xchoice) => {
                        let strx = match xchoice {
                        UseChoice::GEN => "choice gen selected",
                        UseChoice::DIN => "choice date in name selected",
                        UseChoice::PDN => "choice phone name selected",
                        UseChoice::DDT => "choice displayed date selected" };
                       self.usechoice_value = xchoice;
                       self.msg_value = strx.to_string();
                       Task::none()
                    }
                    Message::DtRadioSelected(dchoice) => {
                        let strx = match dchoice {
                        DtChoice::DT => "choice date and time selected",
                        DtChoice::OD => "choice only date selected",
                        DtChoice::OT => "choice only time selected" };
                       self.dtchoice_value = dchoice;
                       self.msg_value = strx.to_string();
                       Task::none()
                    }
                    Message::ABRadioSelected(achoice) => {
                        let strx = match achoice {
                        ABChoice::After => "choice after selected",
                        ABChoice::Before => "choice before selected"};
                       self.abchoice_value = achoice;
                       self.msg_value = strx.to_string();
                       Task::none()
                    }
                    Message::SizeChanged(value) => { self.size_value = value; Task::none() }
// -------------------------
// --- file dialog messages
            Message::FdFilterChanged(fdfilter) => {
                self.fdfilter = fdfilter;
                Task::none()
            }
            Message::FdFileMessage(i, fdfile_message) => {
                if let Some(fdfile) = self.fdfiles.get_mut(i) {
                    fdfile.update(fdfile_message);
                    Task::none()
                } else {
                    Task::none()
                }
            }
            Message::FdListPressed => {
                let (errcd, errstr, newdir, listitems) = get_dirlistc(self.fdoutdir_value.clone(), self.fdgetdiritems.clone());
                self.msg_value = errstr.to_string();
                if errcd == 0 {
                    self.fdfiles.clear();                         
                    self.fdoutdir_value = newdir.to_string();
                    let listitemlen = listitems.len();
                    let newtoi = listitemlen as i32 ;
                    for indexi in 0..newtoi {
                         self.fdfiles.push(FdFile::new(listitems[indexi as usize].clone()));
                    } 
                    self.mess_color = Color::from([0.0, 1.0, 0.0]);
                } else {
                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                }
                Task::none()
            }
            Message::FdSetDirPressed => {
                let a_dir: String = self.fdoutdir_value.clone();
                if Path::new(&a_dir).exists() {
                    self.msg_value = format!("From directory has been set with {}", a_dir);
                    if self.dirset == 1 {
                        let mut icon_int1 = 0;
                        if self.size_value.len() == 0 { 
                            self.msg_value  = "********* List: Icon has no value **********".to_string();
                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                        } else {
                            let icon_int: i32 = self.size_value.parse().unwrap_or(-99);
                            if icon_int > 0 {
                                if (icon_int < 50) | (icon_int > 255) {
                                    self.msg_value  = "********* List: Icon not between 50 and 255 **********".to_string();
                                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                } else {
                                    icon_int1 = icon_int;
                                }
                            } else if icon_int == -99 {
                                self.msg_value  = "********* List: Icon is not an integer **********".to_string();
                                self.mess_color = Color::from([1.0, 0.0, 0.0]);
                            } else {
                                self.msg_value  = "********* List: Icon Size not positive integer **********".to_string();
                                self.mess_color = Color::from([1.0, 0.0, 0.0]);
                            }
                        }
                        if icon_int1 > 0 {
                            self.fromdir_value = a_dir.clone();
                            let dir_path = Path::new(&a_dir);
                            let (errcda, errstra, newlist) = get_fromdirlistm(dir_path.to_path_buf());
                            if errcda == 0 {
                                   self.images.clear();                         
                                   for indexi in 0..newlist.len() {
                                        let linestr = newlist[indexi as usize].clone();
                                        let lineparse: Vec<&str> = linestr[0..].split(" | ").collect();
                                        let filefromx = lineparse[0].to_string();
                                        let fullpath = self.fromdir_value.clone() + "/" + &filefromx;
                                        let newwidth: u32;
                                        let newheight: u32;
                                        if let Ok((iwidth, iheight)) = create_image::image_dimensions(fullpath.clone()) {
                                            if iwidth > iheight {
                                                newwidth = icon_int1 as u32;
                                                newheight = (icon_int1 * iheight as i32 / iwidth as i32) as u32;
                                            } else {
                                                newheight = icon_int1 as u32;
                                                newwidth = (icon_int1 * iwidth as i32 / iheight as i32) as u32;
                                            }
                                            let loadimg = create_image::open(fullpath.clone()).unwrap();
                                            let imgbuffer = create_image::imageops::thumbnail(&loadimg, newwidth, newheight);
                                            let rgbconv = imgbuffer.into_vec();
                                            self
                                               .images
                                               .push(ImageItem::new(newlist[indexi as usize].clone(), rgbconv, newwidth, newheight));
                                        } else {
                                            println!("no wxh fullpath -{}- ", fullpath);
                                        }
                                   }
                                   self.mess_color = Color::from([0.0, 1.0, 0.0]);
                                   self.pagechoice_value = PageChoice::MAIN;
                           
                            } else {
                                self.mess_color = Color::from([1.0, 0.0, 0.0]);
                                self.msg_value = errstra;
                            }
                        }
                    } else {
                        let (errcode, errstr, listitems) = todirpressm(a_dir.clone());
                        self.msg_value = errstr.to_string();
                        if errcode == 0 {
                            self.files.clear();                         
                            let listitemlen = listitems.len();
                            let newtoi = listitemlen as i32 ;
                            for indexi in 0..newtoi {
                                 self
                                    .files
                                    .push(File::new(listitems[indexi as usize].clone()));
                            } 
                            self.mess_color = Color::from([0.0, 1.0, 0.0]);
                            self.todir_value = a_dir.clone();
                            self.pagechoice_value = PageChoice::MAIN;
                        } else {
                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                        }
                    }
                } else {
                    self.msg_value = format!("directory {} does not exist", a_dir);
                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                }
                Task::none()
            }
            Message::FdGetDirItemsChk(chked) => {
                self.fdgetdiritems = chked;
                Task::none()
            } 
            Message::FdNewoutdir(value) => { self.fdoutdir_value = value; Task::none() }
            Message::FdChgDirPressed => {
                let files_selected = self.fdfiles.iter().filter(|fileitem| fileitem.fdcompleted).count();
                if files_selected < 1 {
                    self.msg_value = "no item selected".to_string();
                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                } else if files_selected > 1 {
                    self.msg_value = "more than 1 item selected".to_string();
                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                } else {
                    let mut itemstr: String = " ".to_string();
                    for filesy in self.fdfiles.iter() {
                         if filesy.fdcompleted {
                             itemstr = filesy.fddescription.clone();
                         }
                    }
                    let lineparse: Vec<&str> = itemstr[0..].split(" | ").collect();
                    if lineparse[0] != "DIR" {
                        self.msg_value = format!("{} is not a directory", itemstr);
                        self.mess_color = Color::from([1.0, 0.0, 0.0]);
                    } else {
                        let newdirx: String;
                        if lineparse[2] == "..parent" {
                            newdirx = lineparse[1].to_string();
                        } else {
                            newdirx = format!("{}/{}", self.fdoutdir_value, lineparse[1]);
                        }
                        let (errcd, errstr, newdir, listitems) = get_dirlistc(newdirx.clone(), self.fdgetdiritems.clone());
                        self.msg_value = errstr.to_string();
                        if errcd == 0 {
                            self.fdfiles.clear();                         
                            self.fdoutdir_value = newdir.to_string();
                            let listitemlen = listitems.len();
                            let newtoi = listitemlen as i32 ;
                            for indexi in 0..newtoi {
                                 self.fdfiles.push(FdFile::new(listitems[indexi as usize].clone()));
                            } 
                            self.mess_color = Color::from([0.0, 1.0, 0.0]);
                         } else {
                            self.mess_color = Color::from([1.0, 0.0, 0.0]);
                         }
                    }
                }
                Task::none()
            }
            Message::FdChgDir2Pressed => {
                if !Path::new(&self.fdoutdir_value).exists() {
                    self.msg_value = format!("out directory {} does not exist", self.fdoutdir_value);
                    self.mess_color = Color::from([1.0, 0.0, 0.0]);
                } else {
                    let (errcd, errstr, newdir, listitems) = get_dirlistc(self.fdoutdir_value.clone(), self.fdgetdiritems.clone());
                    self.msg_value = errstr.to_string();
                    if errcd == 0 {
                        self.fdfiles.clear();                         
                        self.fdoutdir_value = newdir.to_string();
                        let listitemlen = listitems.len();
                        let newtoi = listitemlen as i32 ;
                        for indexi in 0..newtoi {
                             self.fdfiles.push(FdFile::new(listitems[indexi as usize].clone()));
                        } 
                        self.mess_color = Color::from([0.0, 1.0, 0.0]);
                    } else {
                        self.mess_color = Color::from([1.0, 0.0, 0.0]);
                    }
                }
                Task::none()
            }
        };
        Task::batch(vec![command, Task::none()])
    }

    fn view(&self) -> Element<Message> {
            let selected_pagechoice = Some(self.pagechoice_value);
            let xa = Radio::new(
                     "Main",
                     PageChoice::MAIN,
                     selected_pagechoice,
                     Message::PageRadioSelected,
            ).size(15);
// --- file dialog button
            let xb = Radio::new(
                     "Get From Directory: ",
                     PageChoice::FD,
                     selected_pagechoice,
                     Message::PageRadioSelected,
            ).size(15);
            let xc = Radio::new(
                     "Get To Directory: ",
                     PageChoice::TD,
                     selected_pagechoice,
                     Message::PageRadioSelected,
            ).size(15);

            let mut topshow = Column::new().spacing(5);
            topshow = topshow.push(container(row![text("Message:").size(20),
                                              text(&self.msg_value).size(20).color(*&self.mess_color),
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
            ));
            topshow = topshow.push(container(row![
                                              xa
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
            ));
            topshow = topshow.push(container(row![
                                              xb, text(&self.fromdir_value).size(15)
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
            ));

            let mut subshow = Column::new().spacing(5);
//            let mut subshow = Column::new().spacing(5).align_x(Alignment::Center);

            if self.dirset > 0 {
                let controlsf = fdview_controls(&self.fdfiles, *&self.fdfilter);
                let filtered_files =
                    self.fdfiles.iter().filter(|file| self.fdfilter.matches(file));

                let mut filescol1 = Column::new().spacing(5);
                let mut n = 0;
                if filtered_files.clone().count() == 0 {
                    filescol1 = filescol1.push(container(row![fdempty_message(match self.fdfilter {
                        Fdfilter::All => "No directory selected or no files in directory",
                        Fdfilter::Active => "All files have been selected",
                        Fdfilter::Completed => "No files have been selected" 
                    })]));
                } else {
                    for filesy in self.fdfiles.iter() {
                         if filesy.fdcompleted {
                             if (self.fdfilter == Fdfilter::All) || (self.fdfilter == Fdfilter::Completed) {
                                 filescol1 = filescol1.push(container(row![filesy.view(n).map(move |message| {
                                    Message::FdFileMessage(n, message)
                                   })]));
                             }
                         } else {
                             if (self.fdfilter == Fdfilter::All) || (self.fdfilter == Fdfilter::Active) {
                                 filescol1 = filescol1.push(container(row![filesy.view(n).map(move |message| {
                                    Message::FdFileMessage(n, message)
                                   })]));
                             }
                         }
                         n = n + 1;
                    }
                }
                let mut filesrow = Row::new().spacing(5);
                filesrow = filesrow.push(container(filescol1).padding(5).width(Length::Fill));
//                filesrow = filesrow.push(container(filescol1).padding(5).width(Length::Fixed(400.0)));
//                filesrow = filesrow.push(container(filescol1).padding(10));

                let scrollable_contentf: Element<Message> =
                  Element::from(scrollable(
                    filesrow
                )
                .height(Length::Fill)
//                .width(Length::Fixed(500.0))
               .direction({
                    let scrollbar = scrollable::Scrollbar::new()
                        .width(10)
                        .margin(10)
                        .scroller_width(10);

                    scrollable::Direction::Both {
                        horizontal: scrollbar,
                        vertical: scrollbar,
                    }
                 })
                ); 
                   subshow = subshow.push(container(row![horizontal_space(),
                                                          checkbox("Get Directory Items", self.fdgetdiritems).on_toggle(Message::FdGetDirItemsChk),
                                                          horizontal_space(),
                                                          button("List Directory Button").on_press(Message::FdListPressed),
                                                          horizontal_space(),
                                                          button("Change Directory Button").on_press(Message::FdChgDirPressed), 
                                                          horizontal_space(),
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
                         ));
                    subshow = subshow.push(container(controlsf
                        ),
                           );
                    subshow = subshow.push(container(scrollable_contentf
                        ),
                           );
                    subshow = subshow.push(container(row![
                                                                         button("Set Directory Button").on_press(Message::FdSetDirPressed),
                                                                         text_input("No directory ...", &self.fdoutdir_value).on_input(Message::FdNewoutdir).padding(5).size(15),
                                                                         button("Change Directory").on_press(Message::FdChgDir2Pressed),
                                                                         
                                              ].align_y(Alignment::Center).spacing(20).padding(5),
                        ));
            }

//            let mut secshow = Column::new().spacing(5).align_x(Alignment::Center);
//            let mut thrshow = Column::new().spacing(5).align_x(Alignment::Center);
            let mut secshow = Column::new().spacing(5);
            let mut thrshow = Column::new().spacing(5);
 
            match self.pagechoice_value  {
// main program
                PageChoice::MAIN => {
                    secshow = secshow.push(container(row![
                                              xc, text(&self.todir_value).size(15)
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
                         ));
                    let controls = view_controls(&self.images, *&self.filter);
                    let filtered_images =
                        self.images.iter().filter(|imageitem| self.filter.matches(imageitem));

                    let mut imagescol1 = Column::new().spacing(10);
                    let mut imagescol2 = Column::new().spacing(10);
                    let mut imagescol3 = Column::new().spacing(10);
                    let mut colpos = 0;
                    let mut n = 0;
                    if filtered_images.clone().count() == 0 {
                        n = 1;
                        imagescol1 = imagescol1.push(container(row![empty_message(match self.filter {
                            Filter::All => "No directory selected or no files in directory",
                            Filter::Active => "All files have been selected",
                            Filter::Completed => "No files have been selected" 
                        })]));
                    } else {
                        for imagesy in self.images.iter() {
                             if imagesy.completed {
                                 if (self.filter == Filter::All) || (self.filter == Filter::Completed) {
                                   if colpos == 0 {
                                     imagescol1 = imagescol1.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                       })]));
                                     colpos  = 1;
                                   } else if colpos == 1 {
                                     imagescol2 = imagescol2.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                       })]));
                                     colpos = 2;
                                   } else if colpos == 2 {
                                     imagescol3 = imagescol3.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                      })]));
                                     colpos = 0;
                                   }
                                }
                             } else {
                                 if (self.filter == Filter::All) || (self.filter == Filter::Active) {
                                   if colpos == 0 {
                                     imagescol1 = imagescol1.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                       })]));
                                     colpos  = 1;
                                   } else if colpos == 1 {
                                     imagescol2 = imagescol2.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                       })]));
                                     colpos = 2;
                                   } else if colpos == 2 {
                                     imagescol3 = imagescol3.push(container(row![imagesy.view(n).map(move |message| {
                                        Message::ImageMessage(n, message)
                                       })]));
                                     colpos = 0;
                                   }
                               }
                             }
                             n = n + 1;
                        }
                    }
                    let mut imagesrow = Row::new().spacing(20);
                    imagesrow = imagesrow.push(container(imagescol1).padding(10).width(Length::Fixed(300.0)));
                    if n > 1 {
                        imagesrow = imagesrow.push(container(imagescol2).padding(10).width(Length::Fixed(300.0)));
                    }
                    if n > 2 {
                        imagesrow = imagesrow.push(container(imagescol3).padding(10).width(Length::Fixed(300.0)));
                    }

                    let scrollable_content: Element<Message> =
                      Element::from(scrollable(
                        imagesrow
                    )
                    .height(Length::Fill)
                    .direction({
                        let scrollbar = scrollable::Scrollbar::new()
                            .width(10)
                            .margin(10)
                            .scroller_width(10);
//                        .anchor(self.anchor);

                        scrollable::Direction::Both {
                            horizontal: scrollbar,
                            vertical: scrollbar,
                        }
                     })
                    ); 

                    let controlsf = view_controlsf(&self.files, *&self.filterf);
                    let filtered_files =
                        self.files.iter().filter(|file| self.filterf.matches(file));

                    let mut filescol1 = Column::new().spacing(10);
                    let mut n = 0;
                    if filtered_files.clone().count() == 0 {
                       filescol1 = filescol1.push(container(row![empty_message(match self.filterf {
                            Filterf::All => "No directory selected or no files in directory",
                            Filterf::Active => "All files have been selected",
                            Filterf::Completed => "No files have been selected" 
                        })]));
                    } else {
                        for filesy in self.files.iter() {
                             if filesy.completed {
                                 if (self.filterf == Filterf::All) || (self.filterf == Filterf::Completed) {
                                     filescol1 = filescol1.push(container(row![filesy.view(n).map(move |message| {
                                        Message::FileMessage(n, message)
                                       })]));
                                 }
                             } else {
                                 if (self.filterf == Filterf::All) || (self.filterf == Filterf::Active) {
                                     filescol1 = filescol1.push(container(row![filesy.view(n).map(move |message| {
                                        Message::FileMessage(n, message)
                                       })]));
                                 }
                             }
                             n = n + 1;
                        }
                    }
                    let mut filesrow = Row::new().spacing(20);
                    filesrow = filesrow.push(container(filescol1).padding(10).width(Length::Fixed(500.0)));

                    let scrollable_contentf: Element<Message> =
                      Element::from(scrollable(
                        filesrow
                    )
                    .height(Length::Fill)
                    .width(Length::Fixed(500.0))
                    .direction({
                        let scrollbar = scrollable::Scrollbar::new()
                            .width(10)
                            .margin(10)
                            .scroller_width(10);
//                        .anchor(self.anchor);

                        scrollable::Direction::Both {
                            horizontal: scrollbar,
                            vertical: scrollbar,
                        }
                     })
                    ); 
                    let selected_usechoice = Some(self.usechoice_value);
                    let ua = Radio::new(
                             "Generate Date",
                             UseChoice::GEN,
                             selected_usechoice,
                             Message::UseRadioSelected,
                    ).size(15);
                    let ub = Radio::new(
                             "Date in Name",
                             UseChoice::DIN,
                             selected_usechoice,
                             Message::UseRadioSelected,
                    ).size(15);
           
                    let uc = Radio::new(
                             "Phone Date Name",
                             UseChoice::PDN,
                             selected_usechoice,
                             Message::UseRadioSelected,
                    ).size(15);
              
                    let ud = Radio::new(
                               "Displayed Date",
                               UseChoice::DDT,
                               selected_usechoice,
                               Message::UseRadioSelected
                    ).size(15);

                    secshow = secshow.push(container(row![ua, ub, uc, ud, horizontal_space(), 
                                                        button("Preview Images").on_press(Message::PreviewPressed),].spacing(80).padding(5),
                         ));

                    let selected_dtchoice = Some(self.dtchoice_value);
                    let da = Radio::new(
                             "Date & Time",
                             DtChoice::DT,
                             selected_dtchoice,
                             Message::DtRadioSelected,
                    ).size(15);
                    let db = Radio::new(
                              "Only Date",
                             DtChoice::OD,
                             selected_dtchoice,
                             Message::DtRadioSelected,
                    ).size(15);
           
                    let dc = Radio::new(
                             "Only Time",
                             DtChoice::OT,
                             selected_dtchoice,
                             Message::DtRadioSelected,
                    ).size(15);
           
//                    let contentdt = row![da, db, dc,].spacing(80).padding(1);
                    secshow = secshow.push(container(row![da, db, dc,].spacing(80).padding(5),
                         ));

                    let selected_abchoice = Some(self.abchoice_value);
                    let aa = Radio::new(
                             "After",
                             ABChoice::After,
                             selected_abchoice,
                             Message::ABRadioSelected,
                    ).size(15);
                    let ab = Radio::new(
                             "Before",
                             ABChoice::Before,
                             selected_abchoice,
                             Message::ABRadioSelected,
                    ).size(15);
                    secshow = secshow.push(container(row![button("Merge").on_press(Message::MergePressed), aa, ab, horizontal_space(), text(" Icon Size: "), 
                                                           text_input("140", &self.size_value).on_input(Message::SizeChanged).padding(2).width(80),].spacing(5).padding(5),
                         ));


//                    let winwidth: f32 = self.screenwidth - 20.0;


                    let columnfrom = column![text("********* FROM *********"), controls, scrollable_content].width(Length::Fill);


                    if self.prevexist || self.currexist || self.afterexist {
                        let mut previewcol = Column::new().spacing(20);
                        if self.prevexist {
                            let previmage = image::Handle::from_rgba(self.prevwidth.clone(), self.prevheight.clone(), self.prevrgb.clone()); 
                            let newph = self.prevheight as f32 + 20.0;
                            previewcol =  previewcol.push(container(image::Viewer::new(previmage).height(Length::Fixed(newph))));
                        }
                        if self.currexist {
                            let currimage = image::Handle::from_rgba(self.currwidth.clone(), self.currheight.clone(), self.currrgb.clone()); 
                            let newch = self.currheight as f32 + 20.0;
                            previewcol =  previewcol.push(container(image::Viewer::new(currimage).height(Length::Fixed(newch))));
                        }
                        if self.afterexist {
                            let afterimage = image::Handle::from_rgba(self.afterwidth.clone(), self.afterheight.clone(), self.afterrgb.clone()); 
                            let newah = self.afterheight as f32 + 20.0;
                            previewcol =  previewcol.push(container(image::Viewer::new(afterimage).height(Length::Fixed(newah))));
                        }
                        let columntoa = column![text("********* TO *********"), controlsf, row![scrollable_contentf, previewcol]].width(Length::Fill);
                        secshow = secshow.push(container(row![columnfrom, columntoa].spacing(5).padding(5),
                           ));
//                    column![messcol, dirbutshow, contentuse, contentdt, contentab, row![columnfrom, columntoa]]
//                           .spacing(5)
//                         .max_width(winwidth)
//                         .padding(10)
//                         .into()
                    } else {
                        let columntob = column![text("********* TO *********"), controlsf, scrollable_contentf].width(Length::Fill);


//                   column![messcol, dirbutshow, contentuse, contentdt, contentab, titlefromto, row![controls, Space::with_width(Length::Fixed(600.0)), controlsf], row![scrollable_content, scrollable_contentf]]
                        secshow = secshow.push(container(row![columnfrom, columntob].spacing(5).padding(5),
                           ));
//                   column![messcol, dirbutshow, contentuse, contentdt, contentab, row![columnfrom, columntob]]
//                         .spacing(1)
//                         .max_width(winwidth)
//                         .padding(10)
//                         .into()
                    }

                },

// --- file dialog setup
                PageChoice::FD => {
                    secshow = subshow;
                },
// --- file dialog setup
                PageChoice::TD => {
                    secshow = secshow.push(container(row![
                                              xc, text(&self.todir_value).size(15)
                                              ].align_y(Alignment::Center).spacing(5).padding(5),
                    ));

                    thrshow = subshow;
                },
// --- end of file dialog
           }
        column![
         topshow,
         secshow,
         thrshow
         ]
         .padding(1)
        .into()
    }
}

#[derive(Debug, Clone)]
struct ImageItem {
    description: String,
    completed: bool,
    rgbconv: Vec<u8>,
    twidth: u32,
    theight: u32,
}

#[derive(Debug, Clone)]
pub enum ImageMessage {
    Completed(bool),
}

impl ImageItem {

    fn new(description: String, rgbconv: Vec<u8>, twidth:  u32, theight: u32,) -> Self {
        ImageItem {
            description,
            completed: false,
            rgbconv,
            twidth,
            theight,
        }
    }

    fn update(&mut self, message: ImageMessage) {
        match message {
            ImageMessage::Completed(completed) => {
                self.completed = completed;
            }
        }
    }

    fn view(&self, _i: usize) -> Element<ImageMessage> {
        let checkbox = checkbox(
            &self.description,
            self.completed).on_toggle(ImageMessage::Completed).width(Length::Fill).text_size(12);
        let newimage = image::Handle::from_rgba(self.twidth.clone(), self.theight.clone(), self.rgbconv.clone()); 
        let colhigh: f32;
        if self.twidth > self.theight {
            colhigh = self.twidth as f32 + 50.0;
        } else {
            colhigh = self.theight as f32 + 50.0;
        }
        column![
           container(
        // This should go away once we unify resource loading on native
        // platforms
             image::Viewer::new(newimage)
                 .height(Length::Fill)
                 .width(Length::Fill),
           )
           .width(Length::Fill),
            checkbox,
        ]
        .align_x(Alignment::Center)
        .height(Length::Fixed(colhigh))
        .spacing(5)
        .into()

    }
}

//#[derive(Debug, Clone, Serialize, Deserialize)]
#[derive(Debug, Clone)]
struct File {
    description: String,
    completed: bool,

}

#[derive(Debug, Clone)]
pub enum FileMessage {
    Completed(bool),
}

impl File {

    fn new(description: String) -> Self {
        File {
            description,
            completed: false,
        }
    }

    fn update(&mut self, message: FileMessage) {
        match message {
            FileMessage::Completed(completed) => {
                self.completed = completed;
            }

        }
    }

    fn view(&self, _i: usize) -> Element<FileMessage> {
                let checkbox = checkbox(
                    &self.description,
                    self.completed).on_toggle(FileMessage::Completed).width(Length::Fixed(500.0));

                row![
                    checkbox,

                ]
                .spacing(20)
                .align_y(Alignment::Center)
                .into()

    }
}


fn view_controlsf(files: &[File], current_filter: Filterf) -> Element<Message> {
    let files_left = files.iter().filter(|file| file.completed).count();

    let filter_button = |label, filterf, current_filter| {
        let label = text(label).size(16);

        let button = button(label).style(if filterf == current_filter {
            button::primary
        } else {
            button::text
        });

        button.on_press(Message::FilterChangedf(filterf)).padding(8)
    };

        row![Space::with_width(Length::Fixed(20.0)),
            text(format!(
            "{} {} selected",
            files_left,
            if files_left == 1 { "file" } else { "files" }
        ))
        .size(16),

            filter_button("All", Filterf::All, current_filter),
            filter_button("Not Selected", Filterf::Active, current_filter),
            filter_button("Selected", Filterf::Completed, current_filter,),
        ]
        .width(Length::Shrink)
        .spacing(10)
    .align_y(Alignment::Center)
    .into()
}




fn view_controls(images: &[ImageItem], current_filter: Filter) -> Element<Message> {
    let images_left = images.iter().filter(|imageitem| imageitem.completed).count();

    let filter_button = |label, filter, current_filter| {
        let label = text(label).size(16);

        let button = button(label).style(if filter == current_filter {
            button::primary
        } else {
            button::text
        });

        button.on_press(Message::FilterChanged(filter)).padding(8)
    };

    row![Space::with_width(Length::Fixed(20.0)),
        text(format!(
            "{} {} selected",
            images_left,
            if images_left == 1 { "file" } else { "files" }
        ))
        .size(16),
        row![
            filter_button("All", Filter::All, current_filter),
            filter_button("Not Selected", Filter::Active, current_filter),
            filter_button("Selected", Filter::Completed, current_filter,),
        ]
        .width(Length::Shrink)
        .spacing(10)
    ]
    .spacing(20)
    .align_y(Alignment::Center)
    .into()
}

//#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Completed,
}

impl Default for Filter {
    fn default() -> Self {
        Filter::All
    }
}

impl Filter {
    fn matches(&self, imageitem: &ImageItem) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => !imageitem.completed,
            Filter::Completed => imageitem.completed,
        }
    }
}
//#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filterf {
    All,
    Active,
    Completed,
}

impl Default for Filterf {
    fn default() -> Self {
        Filterf::All
    }
}

impl Filterf {
    fn matches(&self, file: &File) -> bool {
        match self {
            Filterf::All => true,
            Filterf::Active => !file.completed,
            Filterf::Completed => file.completed,
        }
    }
}

fn empty_message(message: &str) -> Element<'_, Message> {
    container(
        text(message)
            .width(Length::Fill)
            .size(25)
            .align_x(Center)
            .color([0.7, 0.7, 0.7]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(200.0))
    .into()
}
