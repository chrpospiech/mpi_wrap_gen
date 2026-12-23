// Copyright 2026 mpi_wrap_gen C. Pospiech
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// File: mess_size.rs
// Description: ~/tools/Rust/mpi_wrap_gen/src/mess_size.rs
// Author: Dr. Christoph Pospiech

use crate::config::{Languages, XLanguage};
use crate::macros::{comm_partners, mess_size, mpi_call, one_to_many_mess_size, var_name};
use crate::mpi_calls::MpiCallInfo;
use anyhow::Result;
use phf::phf_map;
use regex::Regex;

#[cfg(test)]
mod generate_mess_size_code_tests;

#[cfg(test)]
mod sendrecv;

#[cfg(test)]
mod scatter;

#[cfg(test)]
mod gather;

#[cfg(test)]
mod bcast;

#[cfg(test)]
mod reduce;

#[cfg(test)]
mod allreduce;

#[cfg(test)]
mod scatterv;

#[cfg(test)]
mod gatherv;

#[cfg(test)]
mod allgather;

#[cfg(test)]
mod allgatherv;

#[cfg(test)]
mod alltoall;

#[cfg(test)]
mod alltoallv;

#[cfg(test)]
mod alltoallw;

#[cfg(test)]
mod reduce_scatter_block;

#[cfg(test)]
mod reduce_scatter;

/// Type alias for a function pointer that generates message size code for a specific MPI call.
/// This is used by [`SPECIAL_GENERATORS`] to override the default message size computation
/// in [`generate_mess_size_code`] for MPI calls whose message size can't be derived by the
/// generic single count/datatype pattern (e.g. because they have two message sizes, or because
/// the size depends on the calling rank being root in a collective operation).
///
/// # Description
/// - Depending on the specific MPI implementation, the actual communication pattern
///   may differ, but this cannot be determined from the MPI call alone. Hence, the message size
///   computation relies on the standard communication pattern as described by the MPI standard.
/// - Self-transfers (where the sending and receiving rank are the same) are excluded from the
///   message size computation, even without `MPI_IN_PLACE` being used. However, if `MPI_IN_PLACE`
///   is placed in one of the send or receive buffers, the corresponding count and datatype values
///   are ignored as described in the MPI standard. In this case, the message size is determined
///   solely by the remaining count and datatype values.
/// - For `MPI_Sendrecv`, the message size is computed for both the send and receive operations
///   separately. Transfers involving `MPI_PROC_NULL` are excluded from the message size computation.
/// - For `MPI_Bcast`, it is assumed that there is one message leaving the root process and
///   being received by all remote processes in the communicator. The message size for all these
///   messages is considered to be the same. Only for inter-communicators, MPI ranks in the group
///   of the root process are not participating in the communication. For these ranks, the message
///   size is set to `0`.
/// - For `MPI_reduce`, it is assumed that all remote processes provide their contribution to the
///   reduction operation which is added up while in flight. The root process receives the result
///   and add its contribution after receiving, avoiding the self-transfer.
///   For intercommunicators, the root process only receives the result from the remote group.
///   Hence all message sizes are identical, safe for the MPI ranks in an inter-communicator not
///   participating in the reduction operation.
/// - For most of the other collective MPI calls, the MPI standard provides a description of
///   the communication pattern by elementary send and receive operations. The message size to
///   be computed is the sum of the message sizes of all such operations on the current MPI rank.
///   For `MPI_Scatter[v]`, `MPI_Iscatter[v]`, `MPI_Gather[v]`, and `MPI_Igather[v]`, the root's
///   self-transfer is excluded from the message size computation.
/// - For `MPI_Allxxx` there is no root process. All processes participate equally in the
///   communication by sending out their own data and receiving the result of the operation.
///   We have to check for the corner case of communicator size being 1, where no actual
///   data exchange occurs.
/// - For `MPI_Allreduce`, the message size computation is similar to `MPI_Reduce`, but all
///   ranks contribute to and receive the result, provided there are at least two ranks.
///   Hence, for more than one rank, all message sizes are twice the message size of
///   the result of the reduction operation. In case of an inter-communicator, there are two groups
///   of processes, and the result of the reduction of group A is sent to group B and vice versa.
///   However, as there is only one pair of parameters for count and datatype, the message size
///   is computed based on this single pair, even for inter-communicators. Even with group A and
///   group B having only one process, the message size is still computed based on the single
///   pair of parameters.
/// - For `MPI_Allgather[v]`, each process has a message size component like the root in
///   `MPI_Gather[v]`. For communicator size greater than 1, which includes inter-communicators,
///   we have to add the contribution for sending out the own data to all other processes.
/// - For MPI_Alltoall[v|w], the message size is computed as the sum of all send and receive
///   operations, excluding self-transfers. For communicator with size 1, this guarantees that
///   the message size is 0. However, if sendbuf is set to `MPI_IN_PLACE`, we have to take
///   the information for the send part from the receive side. By MPI standard, `MPI_IN_PLACE`
///   indicates that the send buffer is the same as the receive buffer, so the message size
///   should be the same.
/// - For computing message sizes, MPI_Reduce_scatter_block and MPI_Reduce_scatter relate
///   to MPI_Gather[v] same as MPI_Scatter[v] relates to MPI_Gather[v]: A large message leaves
///   the node to be processed by the reduction operation, a small part travels back to the node.
///   The handling of inter-communicators is simpler than in all other cases, as the MPI standard
///   requests that group_size*recvcount for MPI_Reduce_scatter_block and the sum of all recvcounts
///   for MPI_Reduce_scatter is the same for both groups of the intercommunicator. Therefore,
///   all information needed to compute the message size is available from either group.
///   Also, the in-place option for MPI_Reduce_scatter_block and MPI_Reduce_scatter is affecting
///   the send and receive buffers, but not the message size computation itself.
///   The only corner case left is when the communicator size is 1, in which case the
///   message size is trivially 0.
///
/// # Arguments
/// * `call_info` - Information about the MPI call.
/// * `xlanguage` - A tuple containing the target programming language and\
///   the underscore string for Fortran calls.
///
/// # Returns
/// A `Result` containing the generated C code as a `String` if successful.
type SpecialMessageSizeGenerator = fn(&MpiCallInfo, &XLanguage) -> Result<String>;

/// [`SpecialMessageSizeGenerator`] for MPI_Sendrecv.
/// Message size for sending and receiving in MPI_Sendrecv are added together,
/// taking into account that either the source or destination may be `MPI_PROC_NULL`.
fn generate_mess_size4sendrecv(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    let dest_var = var_name!(call_info, 3, xlanguage);
    let source_var = var_name!(call_info, 8, xlanguage);
    let send_part: Result<String> = mess_size!(
        "message_size +=",
        call_info,
        1, datatype_inx:2,
        xlanguage
    );
    let recv_part: Result<String> = mess_size!(
        "message_size +=",
        call_info,
        6, datatype_inx:7,
        xlanguage
    );
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        if ({} != MPI_PROC_NULL) {{\n\
        {}\n\
        }}\n\
        if ({} != MPI_PROC_NULL) {{\n\
        {}\n\
        }}",
        dest_var, send_part?, source_var, recv_part?
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Bcast.
/// All ranks have the same message size except for those with MPI_PROC_NULL as the root.
fn generate_mess_size4bcast(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        if ({} != MPI_PROC_NULL) {{\n\
        {}
        }}",
        var_name!(call_info, 3, xlanguage),
        mess_size!(
            "message_size = ",
            call_info,
            1, datatype_inx:2,
            xlanguage
        )?
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Reduce.
/// Almost the same as for MPI_Bcast, safe for the index of the root parameter
/// and count and datatype indices.
fn generate_mess_size4reduce(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        if ({} != MPI_PROC_NULL) {{\n\
        {}
        }}",
        var_name!(call_info, 5, xlanguage),
        mess_size!(
            "message_size = ",
            call_info,
            2, datatype_inx:3,
            xlanguage
        )?
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Allreduce.
fn generate_mess_size4allreduce(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {comm_part};\n\
        if (remote_size > 0) {{\n\
        {}\n\
        }}",
        mess_size!(
            "message_size = 2 *",
            call_info,
            2, datatype_inx:3,
            xlanguage
        )?,
        comm_part = comm_partners!(call_info, comm_inx: 5, xlanguage)?,
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Scatter.
fn generate_mess_size4scatter(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    let root_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        1, datatype_inx:2,
        xlanguage
    );
    let remote_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        4, datatype_inx:5,
        xlanguage
    );
    one_to_many_mess_size!(
        call_info,
        root_inx: 6,
        comm_inx: 7,
        root_size: root_part?,
        remote_size: remote_part?,
        xlanguage
    )
}

/// [`SpecialMessageSizeGenerator`] for MPI_Gather.
fn generate_mess_size4gather(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    let root_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        4, datatype_inx:5,
        xlanguage
    );
    let remote_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        1, datatype_inx:2,
        xlanguage
    );
    one_to_many_mess_size!(
        call_info,
        root_inx: 6,
        comm_inx: 7,
        root_size: root_part?,
        remote_size: remote_part?,
        xlanguage
    )
}

/// [`SpecialMessageSizeGenerator`] for MPI_Scatterv.
fn generate_mess_size4scatterv(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    let root_part: Result<String> = mess_size!(
        "message_size =",
        call_info,
        count_array_inx:1, datatype_inx:3,
        xlanguage
    );
    let remote_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        5, datatype_inx:6,
        xlanguage
    );
    one_to_many_mess_size!(
        call_info,
        root_inx: 7,
        comm_inx: 8,
        root_size: root_part?,
        remote_size: remote_part?,
        xlanguage
    )
}

/// [`SpecialMessageSizeGenerator`] for MPI_Gatherv.
fn generate_mess_size4gatherv(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    let root_part: Result<String> = mess_size!(
        "message_size =",
        call_info,
        count_array_inx:4, datatype_inx:6,
        xlanguage
    );
    let remote_part: Result<String> = mess_size!(
        "message_size = remote_size *",
        call_info,
        1, datatype_inx:2,
        xlanguage
    );
    one_to_many_mess_size!(
        call_info,
        root_inx: 7,
        comm_inx: 8,
        root_size: root_part?,
        remote_size: remote_part?,
        xlanguage
    )
}

/// [`SpecialMessageSizeGenerator`] for MPI_Allgather.
fn generate_mess_size4allgather(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {comm_part}\n\
        if (remote_size > 0) {{\n\
        {}\n\
        if ({sendbuf} != MPI_IN_PLACE) {{\n\
        {additional_part}\n\
        }} else {{\n\
        message_size += (MPI_Count) {recv_count} * {recv_type}_size;\n\
        }}\n\
        }}",
        mess_size!(
            "message_size = remote_size *",
            call_info,
            4, datatype_inx:5,
            xlanguage
        )?,
        sendbuf = var_name!(call_info, 0),
        additional_part = mess_size!(
            "message_size +=",
            call_info,
            1, datatype_inx:2,
            xlanguage
        )?,
        comm_part = comm_partners!(call_info, comm_inx: 6, xlanguage)?,
        recv_count = var_name!(call_info, 4, xlanguage),
        recv_type = var_name!(call_info, 5)
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Allgatherv.
fn generate_mess_size4allgatherv(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {comm_part}\n\
        if (remote_size > 0) {{\n\
        {}\n\
        if ({sendbuf} != MPI_IN_PLACE) {{\n\
        {additional_part}\n\
        }} else {{\n\
        message_size += (MPI_Count) {recv_counts}[my_rank]*{recv_type}_size;\n\
        }}\n\
        }}",
        mess_size!(
            "message_size =",
            call_info,
            count_array_inx:4, datatype_inx:6,
            xlanguage
        )?,
        sendbuf = var_name!(call_info, 0),
        additional_part = mess_size!(
            "message_size +=",
            call_info,
            1, datatype_inx:2,
            xlanguage
        )?,
        comm_part = comm_partners!(call_info, comm_inx: 7, xlanguage)?,
        recv_counts = var_name!(call_info, 4),
        recv_type = var_name!(call_info, 6)
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Alltoall.
fn generate_mess_size4alltoall(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {comm_part}\n\
        {recv_part}\n\
        if ({sendbuf} != MPI_IN_PLACE) {{\n\
        {send_part}\n\
        }} else {{\n\
        message_size *= 2;\n\
        }}",
        comm_part = comm_partners!(call_info, comm_inx: 6, xlanguage)?,
        sendbuf = var_name!(call_info, 0),
        recv_part = mess_size!(
            "message_size += remote_size *",
            call_info,
            4, datatype_inx:5,
            xlanguage
        )?,
        send_part = mess_size!(
            "message_size += remote_size *",
            call_info,
            1, datatype_inx:2,
            xlanguage
        )?,
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Alltoall.
fn generate_mess_size4alltoallv(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "{comm_part}\n\
        {recv_part}\n\
        if ({sendbuf} != MPI_IN_PLACE) {{\n\
        {send_part}\n\
        }} else {{\n\
        message_size *= 2;\n\
        }}",
        comm_part = comm_partners!(call_info, comm_inx: 8, xlanguage)?,
        sendbuf = var_name!(call_info, 0),
        recv_part = mess_size!(
            "MPI_Count message_size =",
            call_info,
            count_array_inx:5, datatype_inx:7,
            xlanguage
        )?,
        send_part = mess_size!(
            "message_size +=",
            call_info,
            count_array_inx:1, datatype_inx:3,
            xlanguage
        )?,
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Alltoallw.
fn generate_mess_size4alltoallw(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    Ok(format!(
        "{comm_part}\n\
        {recv_part}\n\
        if ({sendbuf} != MPI_IN_PLACE) {{\n\
        {send_part}\n\
        }} else {{\n\
        message_size *= 2;\n\
        }}",
        comm_part = comm_partners!(call_info, comm_inx: 8, xlanguage)?,
        sendbuf = var_name!(call_info, 0),
        recv_part = mess_size!(
            "MPI_Count message_size =",
            call_info,
            count_array_inx:5, datatype_array_inx:7,
            xlanguage
        )?,
        send_part = mess_size!(
            "message_size +=",
            call_info,
            count_array_inx:1, datatype_array_inx:3,
            xlanguage
        )?,
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Reduce_scatter_block.
fn generate_mess_size4reduce_scatter_block(
    call_info: &MpiCallInfo,
    xlanguage: &XLanguage,
) -> Result<String> {
    let comm = var_name!(call_info, 5);
    let group_size = mpi_call!(comm_size, comm, to_be_declared:"group_size", xlanguage);
    let is_intercomm = mpi_call!(comm_test_inter, comm, to_be_declared:"is_intercomm", xlanguage);
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {group_size}\n\
        {is_intercomm}\n\
        if (is_intercomm || group_size > 1) {{\n\
        {}\n\
        }}",
        mess_size!(
            "message_size = (group_size + 1) *",
            call_info,
            2, datatype_inx:3,
            xlanguage
        )?,
        group_size = group_size,
        is_intercomm = is_intercomm
    ))
}

/// [`SpecialMessageSizeGenerator`] for MPI_Reduce_scatter.
fn generate_mess_size4reduce_scatter(
    call_info: &MpiCallInfo,
    xlanguage: &XLanguage,
) -> Result<String> {
    let comm = var_name!(call_info, 5);
    let group_size = mpi_call!(comm_size, comm, to_be_declared:"group_size", xlanguage);
    let my_rank = mpi_call!(comm_rank, comm, to_be_declared:"my_rank", xlanguage);
    let is_intercomm = mpi_call!(comm_test_inter, comm, to_be_declared:"is_intercomm", xlanguage);
    let correction = format!(
        "total_count += {}[{}];\n",
        var_name!(call_info, 2),
        "my_rank"
    );
    Ok(format!(
        "MPI_Count message_size = 0;\n\
        {group_size}\n\
        {my_rank}\n\
        {is_intercomm}\n\
        if (is_intercomm || group_size > 1) {{\n\
        {}\n\
        }}",
        mess_size!(
            "message_size =",
            call_info, "group_size",
            count_array_inx:2, 3,
            correction: &correction,
            xlanguage
        )?,
        group_size = group_size,
        my_rank = my_rank,
        is_intercomm = is_intercomm
    ))
}

static SPECIAL_GENERATORS: phf::Map<&'static str, SpecialMessageSizeGenerator> = phf_map! {
    "Bcast" => generate_mess_size4bcast,
    "Ibcast" => generate_mess_size4bcast,
    "Sendrecv" => generate_mess_size4sendrecv,
    "Scatter" => generate_mess_size4scatter,
    "Iscatter" => generate_mess_size4scatter,
    "Gather" => generate_mess_size4gather,
    "Igather" => generate_mess_size4gather,
    "Gatherv" => generate_mess_size4gatherv,
    "Igatherv" => generate_mess_size4gatherv,
    "Scatterv" => generate_mess_size4scatterv,
    "Iscatterv" => generate_mess_size4scatterv,
    "Reduce" => generate_mess_size4reduce,
    "Ireduce" => generate_mess_size4reduce,
    "Allreduce" => generate_mess_size4allreduce,
    "Iallreduce" => generate_mess_size4allreduce,
    "Reduce_scatter_block" => generate_mess_size4reduce_scatter_block,
    "Ireduce_scatter_block" => generate_mess_size4reduce_scatter_block,
    "Reduce_scatter" => generate_mess_size4reduce_scatter,
    "Ireduce_scatter" => generate_mess_size4reduce_scatter,
    "Allgather" => generate_mess_size4allgather,
    "Iallgather" => generate_mess_size4allgather,
    "Allgatherv" => generate_mess_size4allgatherv,
    "Iallgatherv" => generate_mess_size4allgatherv,
    "Alltoall" => generate_mess_size4alltoall,
    "Ialltoall" => generate_mess_size4alltoall,
    "Alltoallv" => generate_mess_size4alltoallv,
    "Ialltoallv" => generate_mess_size4alltoallv,
    "Alltoallw" => generate_mess_size4alltoallw,
    "Ialltoallw" => generate_mess_size4alltoallw,
};

/// Generates a string that contains C code for computing the size of an MPI message.
///
/// First, the function looks up the MPI call (i.e. `call_info.0`) in the
/// special generators map.
///
///  * If a special generator is found for the MPI call, it is invoked to
///    generate the message size code.
///  * If no special generator is found, the function proceeds with the default
///    message size computation logic.
///
/// The default message size computation logic starts by joining the parameter
/// `call_info.1` is joined to a single string with `,` as separator.
/// Then this string is searched for matches of the following regular expression:
///
/// ```regex
/// .*void\*\s+\w+,int\s+(\w+),MPI_Datatype\s+(\w+)
/// ```
///
/// If no matches are found, the string "int message_size = -1;" is returned.
/// The default message size of -1 indicates that this MPI call does not have a
/// meaningful message size.
///
/// If a match is found, the variable names captured by the regular expression are
/// placed into the generated C code to compute the message size.
/// Depending on the values of `language` and `underscores` the generated code
/// contains the appropriate call to MPI_Type_size to extract the size of the
/// MPI datatype into a variable type_size. Then the total message size is
/// computed as `int message_size = count * type_size;`
///
/// The data type of `message_size` has to be `int` to match the
///
/// # Arguments
/// * `call_info` - Information about the MPI call.
/// * `xlanguage` - A tuple containing the target programming language and\
///   the underscore string for Fortran calls.
///
/// # Returns
/// A `Result` containing the generated C code as a `String` if successful.
///
/// # Example
/// ```no_run
/// use mpi_wrap_gen::config::{Languages, XLanguage, create_xlanguage};
/// use mpi_wrap_gen::mess_size::generate_mess_size_code;
/// use mpi_wrap_gen::mpi_calls::MpiCallInfo;
///
/// let call_info: MpiCallInfo = ("Send".to_string(),
///     vec!["const void* buf".to_string(),
///          "int count".to_string(),
///          "MPI_Datatype datatype".to_string(),
///          "int dest".to_string(),
///          "int tag".to_string(),
///          "MPI_Comm comm".to_string()]);
/// let xlanguage = create_xlanguage(Languages::C, 0);
/// let result = generate_mess_size_code(&call_info, &xlanguage);
/// match result {
///     Ok(code) => println!("Generated code: {}", code),
///     Err(e) => eprintln!("Error generating code: {}", e),
/// }
/// ```
///
pub fn generate_mess_size_code(call_info: &MpiCallInfo, xlanguage: &XLanguage) -> Result<String> {
    // Check if there is a special generator for this MPI call
    if let Some(generator) = SPECIAL_GENERATORS.get(call_info.0.as_str()) {
        return generator(call_info, xlanguage);
    }
    // Join call_info.1 into a single string with `,` as separator
    let joined_parameters = call_info.1.join(",");
    // Search for matches of the regular expression in the joined parameters string
    let re = Regex::new(r".*void\*\s+\w+,int\s+(\w+),MPI_Datatype\s+(\w+)")?;
    let captures = re.captures(&joined_parameters);
    // If no matches are found, return a default message size of -1.
    if captures.is_none() {
        return Ok("MPI_Count message_size = -1;".to_string());
    }
    let count_var = &captures.as_ref().unwrap()[1];
    let datatype_var = &captures.as_ref().unwrap()[2];
    // dummy call to the var_name macro to extract the variable name for the count parameter
    let _count_var = var_name!(call_info, 1);
    mess_size!(
        "MPI_Count message_size =",
        count_var,
        datatype_var,
        xlanguage
    )
}
