use crate::domain::model::file_entry::{FileEntry, FileWithMetadata};
use crate::infrastructure::database::binary_format::UuidSqlite;
use crate::infrastructure::database::entities::{FileWithMetadataDto, NewFileEntryDto};

impl From<FileWithMetadataDto> for FileWithMetadata {
    fn from(dto: FileWithMetadataDto) -> Self {
        Self {
            category_name: dto.category_name,
            drive_name: dto.drive_name,
            drive_available_space: dto.drive_available_space.cast_unsigned(),
            drive_insertion_time: dto.drive_insertion_time,
            path: dto.path,
            size_bytes: dto.weight.cast_unsigned(),
        }
    }
}

impl From<(&FileEntry, UuidSqlite)> for NewFileEntryDto {
    fn from((file, drive_id): (&FileEntry, UuidSqlite)) -> Self {
        Self {
            id: UuidSqlite::new(),
            drive_id,
            path: file.path.clone(),
            weight: file.size_bytes.cast_signed(),
        }
    }
}
