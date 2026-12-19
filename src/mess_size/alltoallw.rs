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

use super::*;
use crate::config::create_xlanguage;

fn alltoallw_call_info(name: &str) -> MpiCallInfo {
    let mut parameters = vec![
        "const void* sendbuf".to_string(),
        "const int sendcounts[]".to_string(),
        "const int sdispls[]".to_string(),
        "const MPI_Datatype sendtypes[]".to_string(),
        "void* recvbuf".to_string(),
        "const int recvcounts[]".to_string(),
        "const int rdispls[]".to_string(),
        "const MPI_Datatype recvtypes[]".to_string(),
        "MPI_Comm comm".to_string(),
    ];
    if name == "Ialltoallw" {
        parameters.push("MPI_Request *request".to_string());
    }
    (name.to_string(), parameters)
}

#[test]
fn test_alltoallw_c() -> Result<()> {
    for name in ["Alltoallw", "Ialltoallw"] {
        let call_info = alltoallw_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::C, 0))?;
        assert_eq!(
            code,
            concat!(
                "int remote_size = 0;\n",
                "int my_rank = 0;\n",
                "int is_intercomm;\n",
                "PMPI_Comm_test_inter(comm, &is_intercomm);\n",
                "if (is_intercomm) {\n",
                "PMPI_Comm_remote_size(comm, &remote_size);\n",
                "// End of inter-communicator code\n",
                "} else {\n",
                "// Intra-communicator code\n",
                "PMPI_Comm_rank(comm, &my_rank);\n",
                "PMPI_Comm_size(comm, &remote_size);\n",
                "remote_size -= 1;\n",
                "}\n",
                "// End of intra-communicator code\n",
                "MPI_Count message_size = 0;\n",
                "int recvtypes_size;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "PMPI_Type_size(recvtypes[i], &recvtypes_size);\n",
                "message_size += (MPI_Count) recvcounts[i] * recvtypes_size;\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "PMPI_Type_size(recvtypes[remote_size], &recvtypes_size);\n",
                "message_size += (MPI_Count) recvcounts[remote_size] * recvtypes_size;\n",
                "PMPI_Type_size(recvtypes[my_rank], &recvtypes_size);\n",
                "message_size -= (MPI_Count) recvcounts[my_rank] * recvtypes_size;\n",
                "}\n",
                "if (sendbuf != MPI_IN_PLACE) {\n",
                "message_size += 0;\n",
                "int sendtypes_size;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "PMPI_Type_size(sendtypes[i], &sendtypes_size);\n",
                "message_size += (MPI_Count) sendcounts[i] * sendtypes_size;\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "PMPI_Type_size(sendtypes[remote_size], &sendtypes_size);\n",
                "message_size += (MPI_Count) sendcounts[remote_size] * sendtypes_size;\n",
                "PMPI_Type_size(sendtypes[my_rank], &sendtypes_size);\n",
                "message_size -= (MPI_Count) sendcounts[my_rank] * sendtypes_size;\n",
                "}\n",
                "} else {\n",
                "message_size *= 2;\n",
                "}",
            )
        );
    }
    Ok(())
}

#[test]
fn test_alltoallw_fortran() -> Result<()> {
    for name in ["Alltoallw", "Ialltoallw"] {
        let call_info = alltoallw_call_info(name);
        let code = generate_mess_size_code(&call_info, &create_xlanguage(Languages::Fortran, 1))?;
        assert_eq!(
            code,
            concat!(
                "MPI_Fint remote_size = 0;\n",
                "MPI_Fint my_rank = 0;\n",
                "MPI_Fint is_intercomm;\n",
                "MPI_Fint ierror_is_intercomm;\n",
                "pmpi_comm_test_inter_(comm, &is_intercomm, &ierror_is_intercomm);\n",
                "if (is_intercomm) {\n",
                "MPI_Fint ierror_remote_size;\n",
                "pmpi_comm_remote_size_(comm, &remote_size, &ierror_remote_size);\n",
                "// End of inter-communicator code\n",
                "} else {\n",
                "// Intra-communicator code\n",
                "MPI_Fint ierror_my_rank;\n",
                "pmpi_comm_rank_(comm, &my_rank, &ierror_my_rank);\n",
                "MPI_Fint ierror_remote_size;\n",
                "pmpi_comm_size_(comm, &remote_size, &ierror_remote_size);\n",
                "remote_size -= 1;\n",
                "}\n",
                "// End of intra-communicator code\n",
                "MPI_Count message_size = 0;\n",
                "MPI_Fint recvtypes_size;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "{\n",
                "MPI_Fint ierror_recvtypes_size;\n",
                "pmpi_type_size_(recvtypes + i, &recvtypes_size, &ierror_recvtypes_size);\n",
                "}\n",
                "message_size += (MPI_Count) recvcounts[i] * recvtypes_size;\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "{\n",
                "MPI_Fint ierror_recvtypes_size;\n",
                "pmpi_type_size_(recvtypes + remote_size, &recvtypes_size, &ierror_recvtypes_size);\n",
                "}\n",
                "message_size += (MPI_Count) recvcounts[remote_size] * recvtypes_size;\n",
                "{\n",
                "MPI_Fint ierror_recvtypes_size;\n",
                "pmpi_type_size_(recvtypes + my_rank, &recvtypes_size, &ierror_recvtypes_size);\n",
                "}\n",
                "message_size -= (MPI_Count) recvcounts[my_rank] * recvtypes_size;\n",
                "}\n",
                "if (sendbuf != MPI_IN_PLACE) {\n",
                "message_size += 0;\n",
                "MPI_Fint sendtypes_size;\n",
                "for (int i = 0; i < remote_size; i++) {\n",
                "{\n",
                "MPI_Fint ierror_sendtypes_size;\n",
                "pmpi_type_size_(sendtypes + i, &sendtypes_size, &ierror_sendtypes_size);\n",
                "}\n",
                "message_size += (MPI_Count) sendcounts[i] * sendtypes_size;\n",
                "}\n",
                "if (!is_intercomm) {\n",
                "{\n",
                "MPI_Fint ierror_sendtypes_size;\n",
                "pmpi_type_size_(sendtypes + remote_size, &sendtypes_size, &ierror_sendtypes_size);\n",
                "}\n",
                "message_size += (MPI_Count) sendcounts[remote_size] * sendtypes_size;\n",
                "{\n",
                "MPI_Fint ierror_sendtypes_size;\n",
                "pmpi_type_size_(sendtypes + my_rank, &sendtypes_size, &ierror_sendtypes_size);\n",
                "}\n",
                "message_size -= (MPI_Count) sendcounts[my_rank] * sendtypes_size;\n",
                "}\n",
                "} else {\n",
                "message_size *= 2;\n",
                "}",
            )
        );
    }
    Ok(())
}
