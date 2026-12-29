use crate::{
    payloads,
    requests::Payload,
    types::{
        InputFile, InputFileLike, InputMedia, InputPaidMedia, InputPollMedia, InputPollOptionMedia,
        InputSticker,
    },
};

/// Payloads that need to be sent as `multipart/form-data` because they contain
/// files inside.
pub trait MultipartPayload: Payload {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile));

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile));
}

impl MultipartPayload for payloads::SendPaidMedia {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.media.iter().flat_map(InputPaidMedia::files).for_each(|f| f.copy_into(into))
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.media.iter_mut().flat_map(InputPaidMedia::files_mut).for_each(|f| f.move_into(into))
    }
}

impl MultipartPayload for payloads::SendMediaGroup {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.media.iter().flat_map(InputMedia::files).for_each(|f| f.copy_into(into))
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.media.iter_mut().flat_map(InputMedia::files_mut).for_each(|f| f.move_into(into))
    }
}

impl MultipartPayload for payloads::EditMessageMedia {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.media.files().for_each(|f| f.copy_into(into))
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.media.files_mut().for_each(|f| f.move_into(into))
    }
}

impl MultipartPayload for payloads::EditMessageMediaInline {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.media.files().for_each(|f| f.copy_into(into))
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.media.files_mut().for_each(|f| f.move_into(into))
    }
}

impl MultipartPayload for payloads::SendPoll {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.options
            .iter()
            .filter_map(|option| option.media.as_ref())
            .flat_map(InputPollOptionMedia::files)
            .for_each(|f| f.copy_into(into));
        self.media
            .as_ref()
            .into_iter()
            .flat_map(InputPollMedia::files)
            .for_each(|f| f.copy_into(into));
        self.explanation_media
            .as_ref()
            .into_iter()
            .flat_map(InputPollMedia::files)
            .for_each(|f| f.copy_into(into));
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.options
            .iter_mut()
            .filter_map(|option| option.media.as_mut())
            .flat_map(InputPollOptionMedia::files_mut)
            .for_each(|f| f.move_into(into));
        self.media
            .as_mut()
            .into_iter()
            .flat_map(InputPollMedia::files_mut)
            .for_each(|f| f.move_into(into));
        self.explanation_media
            .as_mut()
            .into_iter()
            .flat_map(InputPollMedia::files_mut)
            .for_each(|f| f.move_into(into));
    }
}

impl MultipartPayload for payloads::CreateNewStickerSet {
    fn copy_files(&self, into: &mut dyn FnMut(InputFile)) {
        self.stickers
            .iter()
            .for_each(|InputSticker { sticker: f, .. }: &InputSticker| f.copy_into(into))
    }

    fn move_files(&mut self, into: &mut dyn FnMut(InputFile)) {
        self.stickers
            .iter_mut()
            .for_each(|InputSticker { sticker: f, .. }: &mut InputSticker| f.move_into(into))
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        payloads::{SendPoll, SendPollSetters as _},
        types::{
            ChatId, InputFile, InputMediaAnimation, InputMediaLivePhoto, InputMediaPhoto,
            InputPollMedia, InputPollOption, InputPollOptionMedia,
        },
    };

    use super::MultipartPayload;

    #[test]
    fn send_poll_collects_all_files() {
        let payload = SendPoll::new(
            ChatId(1),
            "question",
            vec![InputPollOption::new("option").media(InputPollOptionMedia::Animation(
                InputMediaAnimation::new(InputFile::memory("animation"))
                    .thumbnail(InputFile::memory("thumbnail")),
            ))],
        )
        .media(InputPollMedia::LivePhoto(InputMediaLivePhoto::new(
            InputFile::memory("live_photo"),
            InputFile::memory("photo"),
        )))
        .explanation_media(InputPollMedia::Photo(InputMediaPhoto::new(InputFile::memory(
            "explanation",
        ))));

        let mut copied = 0;
        payload.copy_files(&mut |_| copied += 1);
        assert_eq!(copied, 5);

        let mut moved = 0;
        payload.clone().move_files(&mut |_| moved += 1);
        assert_eq!(moved, 5);
    }
}
